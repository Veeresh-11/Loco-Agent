//! Linux-only, workspace-root anchored snapshot acquisition using openat2.
//! Fail closed when the syscall or required resolution flags are unavailable.

use std::fs::{File, OpenOptions};
use std::io::{Read};
use std::path::{Path, PathBuf};

use rustix::fs::{openat2, Mode, OFlags, ResolveFlags};
use rustix::fd::OwnedFd;

use crate::snapshot_payload::{
    build_snapshot_contract, CapturedWorkspaceSnapshot, SnapshotCaptureRequest,
    SnapshotPayloadError, WorkspaceSnapshotAdapter, MAX_SNAPSHOT_BYTES,
};

#[derive(Debug)]
pub enum LinuxSnapshotAdapterError {
    InvalidRoot,
}

#[cfg(target_os = "linux")]
fn metadata_matches(before: &std::fs::Metadata, after: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    before.dev() == after.dev()
        && before.ino() == after.ino()
        && before.len() == after.len()
        && before.nlink() == after.nlink()
        && before.mtime() == after.mtime()
        && before.mtime_nsec() == after.mtime_nsec()
        && before.ctime() == after.ctime()
        && before.ctime_nsec() == after.ctime_nsec()
}

pub struct LinuxWorkspaceSnapshotAdapter {
    root: File,
    canonical_root: PathBuf,
    workspace_id: String,
}

impl LinuxWorkspaceSnapshotAdapter {
    /// Canonicalize and open the root once; future captures use this directory handle.
    pub fn new(root: impl AsRef<Path>, workspace_id: impl Into<String>) -> Result<Self, LinuxSnapshotAdapterError> {
        let canonical_root = std::fs::canonicalize(root).map_err(|_| LinuxSnapshotAdapterError::InvalidRoot)?;
        let root = OpenOptions::new().read(true).open(&canonical_root)
            .map_err(|_| LinuxSnapshotAdapterError::InvalidRoot)?;
        if !root.metadata().map_err(|_| LinuxSnapshotAdapterError::InvalidRoot)?.is_dir() {
            return Err(LinuxSnapshotAdapterError::InvalidRoot);
        }
        let workspace_id = workspace_id.into();
        if workspace_id.trim().is_empty() { return Err(LinuxSnapshotAdapterError::InvalidRoot); }
        Ok(Self { root, canonical_root, workspace_id })
    }

    pub fn root_path(&self) -> &Path { &self.canonical_root }

    // Keep this seam private: production capture uses a no-op callback, while
    // unit tests can coordinate a namespace replacement after openat2 has
    // acquired the descriptor but before bytes are read from that descriptor.
    fn capture_with_after_open<F>(
        &self,
        request: &SnapshotCaptureRequest,
        after_open: F,
    ) -> Result<CapturedWorkspaceSnapshot, SnapshotPayloadError>
    where
        F: FnOnce(),
    {
        let fd: OwnedFd = openat2(
            &self.root,
            request.relative_path(),
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
            ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
        ).map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;

        let mut file = File::from(fd);
        let metadata = file.metadata().map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        if !metadata.is_file() { return Err(SnapshotPayloadError::InvalidFileType); }
        // Strict provenance policy: reject files with multiple hard links because
        // another path outside this workspace may reference the same inode.
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 { return Err(SnapshotPayloadError::HardLinkNotAllowed); }
        let limit = MAX_SNAPSHOT_BYTES.min(request.max_bytes());
        if metadata.len() > limit as u64 { return Err(SnapshotPayloadError::LimitExceeded); }

        // The descriptor and its initial provenance metadata are now captured.
        // Test coordination places the atomic rename before the bounded read,
        // while this capture invocation is still in flight.
        after_open();

        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        (&mut file).take(limit as u64 + 1).read_to_end(&mut bytes)
            .map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        if bytes.len() > limit { return Err(SnapshotPayloadError::LimitExceeded); }

        // Best-effort mutation detection: compare handle metadata before/after
        // the bounded read. The captured-byte digest remains authoritative;
        // metadata checks are not an atomic snapshot guarantee.
        let after = file.metadata().map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        if !metadata_matches(&metadata, &after) {
            return Err(SnapshotPayloadError::AcquisitionFailed);
        }

        let identity = format!("dev:{}:ino:{}:captured_len:{}", metadata.dev(), metadata.ino(), bytes.len());
        let contract = build_snapshot_contract(&self.workspace_id, request.relative_path(), &identity, &bytes)?;
        CapturedWorkspaceSnapshot::new(contract, bytes)
    }
}

impl WorkspaceSnapshotAdapter for LinuxWorkspaceSnapshotAdapter {
    fn capture(&self, request: &SnapshotCaptureRequest) -> Result<CapturedWorkspaceSnapshot, SnapshotPayloadError> {
        self.capture_with_after_open(request, || {})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use crate::snapshot_payload::SnapshotCaptureRequest;

    #[test]
    fn metadata_comparison_detects_content_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mutable");
        std::fs::write(&path, b"before").unwrap();
        let before = std::fs::metadata(&path).unwrap();
        // Length and timestamps are descriptor/filesystem-derived and should
        // change after a content mutation; use length to make this deterministic.
        std::fs::write(&path, b"after plus bytes").unwrap();
        let after = std::fs::metadata(&path).unwrap();
        assert!(!metadata_matches(&before, &after));
    }

    #[test]
    fn metadata_comparison_accepts_unchanged_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stable");
        std::fs::write(&path, b"stable").unwrap();
        let before = std::fs::metadata(&path).unwrap();
        let after = std::fs::metadata(&path).unwrap();
        assert!(metadata_matches(&before, &after));
    }


    #[test]
    fn capture_fails_closed_when_path_is_replaced_during_in_flight_read() {
        use std::sync::mpsc;
        use std::thread;

        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");
        let replacement = dir.path().join("replacement.tmp");
        let first = vec![b'A'; 4096];
        let second = vec![b'B'; 8192];
        std::fs::write(&target, &first).unwrap();

        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        let request = SnapshotCaptureRequest::new("target.txt", 8192).unwrap();
        let (descriptor_opened_tx, descriptor_opened_rx) = mpsc::channel();
        let (replacement_done_tx, replacement_done_rx) = mpsc::channel();
        let writer_target = target.clone();
        let second_writer = second.clone();

        let writer = thread::spawn(move || {
            descriptor_opened_rx.recv().expect("capture must open and inspect target first");
            std::fs::write(&replacement, &second_writer).unwrap();
            std::fs::rename(&replacement, &writer_target).unwrap();
            replacement_done_tx.send(()).unwrap();
        });

        // The callback runs after descriptor acquisition and initial metadata
        // validation, then blocks the read until the writer atomically replaces
        // the path. This proves replacement occurs during this capture call.
        let capture_result = adapter.capture_with_after_open(&request, || {
            descriptor_opened_tx.send(()).unwrap();
            replacement_done_rx.recv().expect("writer must finish replacement");
        });
        writer.join().unwrap();

        assert_eq!(std::fs::read(&target).unwrap(), second);
        assert!(matches!(
            capture_result,
            Err(SnapshotPayloadError::AcquisitionFailed)
        ), "capture must fail closed when descriptor metadata changes during replacement");

        // A subsequent capture of the stable replacement must still succeed.
        let stable_capture = adapter.capture(&request).unwrap();
        assert_eq!(stable_capture.bytes(), vec![b'B'; 8192].as_slice());
        assert_eq!(stable_capture.snapshot().byte_length, second.len() as u64);
        assert_eq!(
            crate::snapshot_payload::validate_snapshot_payload(stable_capture.snapshot(), stable_capture.bytes()),
            Ok(())
        );
    }

    #[test]
    fn captures_consistent_payload_during_atomic_path_replacement_stress() {
        use std::sync::{Arc, Barrier};
        use std::thread;

        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");
        let first = vec![b'A'; 4096];
        let second = vec![b'B'; 8192];
        std::fs::write(&target, &first).unwrap();

        let adapter = Arc::new(LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap());
        let barrier = Arc::new(Barrier::new(2));
        let writer_target = target.clone();
        let writer_barrier = barrier.clone();
        let first_writer = first.clone();
        let second_writer = second.clone();
        let writer = thread::spawn(move || {
            writer_barrier.wait();
            for i in 0..100 {
                let replacement = writer_target.with_file_name(format!("replacement-{i}.tmp"));
                let bytes = if i % 2 == 0 { &first_writer } else { &second_writer };
                std::fs::write(&replacement, bytes).unwrap();
                std::fs::rename(&replacement, &writer_target).unwrap();
            }
        });

        barrier.wait();
        let request = SnapshotCaptureRequest::new("target.txt", 8192).unwrap();
        let mut successful_captures = 0usize;
        for _ in 0..100 {
            if let Ok(captured) = adapter.capture(&request) {
                successful_captures += 1;
                let bytes = captured.bytes();
                assert!(bytes == first.as_slice() || bytes == second.as_slice(),
                    "capture returned unexpected partial or mixed payload");
                assert_eq!(captured.snapshot().byte_length, bytes.len() as u64);
                assert_eq!(crate::snapshot_payload::validate_snapshot_payload(captured.snapshot(), bytes), Ok(()));
            }
        }
        writer.join().unwrap();
        assert!(successful_captures > 0, "stress loop never produced a successful capture");
    }


    #[test]
    fn captures_regular_file_and_empty_file() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("sample.txt"), b"hello").unwrap();
        std::fs::write(dir.path().join("empty.txt"), b"").unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        let a = adapter.capture(&SnapshotCaptureRequest::new("sample.txt", 100).unwrap()).unwrap();
        let b = adapter.capture(&SnapshotCaptureRequest::new("empty.txt", 100).unwrap()).unwrap();
        assert_eq!(a.bytes(), b"hello");
        assert!(b.bytes().is_empty());
    }

    #[test]
    fn rejects_symlinks_and_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret"), b"secret").unwrap();
        symlink(outside.path().join("secret"), dir.path().join("link")).unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        assert!(adapter.capture(&SnapshotCaptureRequest::new("link", 100).unwrap()).is_err());
        assert!(SnapshotCaptureRequest::new("../secret", 100).is_err());
    }

    #[test]
    fn accepts_exact_request_limit_and_rejects_one_byte_over() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("exact"), b"1234").unwrap();
        std::fs::write(dir.path().join("over"), b"12345").unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        let exact = adapter.capture(&SnapshotCaptureRequest::new("exact", 4).unwrap()).unwrap();
        assert_eq!(exact.bytes(), b"1234");
        assert!(matches!(
            adapter.capture(&SnapshotCaptureRequest::new("over", 4).unwrap()),
            Err(SnapshotPayloadError::LimitExceeded)
        ));
    }

    #[test]
    fn rejects_directory_and_intermediate_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("nested")).unwrap();
        std::fs::write(outside.path().join("target.txt"), b"outside").unwrap();
        symlink(outside.path(), dir.path().join("linked-dir")).unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        assert!(matches!(
            adapter.capture(&SnapshotCaptureRequest::new("nested", 100).unwrap()),
            Err(SnapshotPayloadError::InvalidFileType)
        ));
        assert!(adapter.capture(&SnapshotCaptureRequest::new("linked-dir/target.txt", 100).unwrap()).is_err());
    }

    #[test]
    fn rejects_missing_target_without_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        assert_eq!(
            adapter.capture(&SnapshotCaptureRequest::new("missing.txt", 100).unwrap()),
            Err(SnapshotPayloadError::AcquisitionFailed)
        );
    }

    #[test]
    fn rejects_hard_linked_file_under_strict_provenance_policy() {
        let workspace = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("origin.txt"), b"shared data").unwrap();
        std::fs::hard_link(outside.path().join("origin.txt"), workspace.path().join("inside.txt")).unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(workspace.path(), "workspace").unwrap();
        assert!(matches!(
            adapter.capture(&SnapshotCaptureRequest::new("inside.txt", 100).unwrap()),
            Err(SnapshotPayloadError::HardLinkNotAllowed)
        ));
    }

    #[test]
    fn fifo_target_is_rejected_without_blocking() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        let c_path = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: c_path is a valid NUL-terminated path; mkfifo only creates a
        // named FIFO at that path and does not dereference Rust memory.
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
        assert_eq!(result, 0, "mkfifo failed");
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        assert!(matches!(
            adapter.capture(&SnapshotCaptureRequest::new("pipe", 64).unwrap()),
            Err(SnapshotPayloadError::InvalidFileType)
        ));
    }

    #[test]
    fn enforces_request_limit() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("data"), b"12345").unwrap();
        let adapter = LinuxWorkspaceSnapshotAdapter::new(dir.path(), "workspace").unwrap();
        assert!(matches!(adapter.capture(&SnapshotCaptureRequest::new("data", 4).unwrap()),
            Err(SnapshotPayloadError::LimitExceeded)));
    }
}
