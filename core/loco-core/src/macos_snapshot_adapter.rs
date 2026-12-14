//! macOS workspace-root anchored snapshot acquisition using descriptor-relative opens.
use std::fs::File;
use std::io::Read;
use std::path::{Component,Path,PathBuf};
use rustix::fs::{openat,Mode,OFlags};
use crate::snapshot_payload::{build_snapshot_contract,CapturedWorkspaceSnapshot,SnapshotCaptureRequest,SnapshotPayloadError,WorkspaceSnapshotAdapter,MAX_SNAPSHOT_BYTES};

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum MacOsSnapshotAdapterError { InvalidRoot, InvalidWorkspaceId }

#[cfg(target_os="macos")]
fn metadata_matches(a:&std::fs::Metadata,b:&std::fs::Metadata)->bool {
 use std::os::unix::fs::MetadataExt;
 a.dev()==b.dev() && a.ino()==b.ino() && a.len()==b.len() && a.nlink()==b.nlink()
 && a.mtime()==b.mtime() && a.mtime_nsec()==b.mtime_nsec()
 && a.ctime()==b.ctime() && a.ctime_nsec()==b.ctime_nsec()
}

pub struct MacOsWorkspaceSnapshotAdapter { root:File, root_device:u64, workspace_id:String, canonical_root:PathBuf }
impl MacOsWorkspaceSnapshotAdapter {
 /// Opens the absolute workspace root in one kernel-enforced beneath-root
 /// resolution from "/". No intermediate directory descriptor is retained.
 pub fn new(root_path:impl AsRef<Path>,workspace_id:impl Into<String>)->Result<Self,MacOsSnapshotAdapterError>{
  Self::new_with_before_open_hook(root_path, workspace_id, || {})
 }

 fn new_with_before_open_hook<F>(
  root_path:impl AsRef<Path>,
  workspace_id:impl Into<String>,
  before_open:F,
 )->Result<Self,MacOsSnapshotAdapterError>
 where F:FnOnce() {
  use std::os::unix::fs::MetadataExt;
  let path=root_path.as_ref();
  if !path.is_absolute(){return Err(MacOsSnapshotAdapterError::InvalidRoot)}
  let workspace_id=workspace_id.into();
  if workspace_id.trim().is_empty(){return Err(MacOsSnapshotAdapterError::InvalidWorkspaceId)}
  let mut relative_components=Vec::new();
  let mut canonical=PathBuf::from("/");
  let mut seen=false;
  for component in path.components(){
   match component {
    Component::RootDir=>{},
    Component::Normal(name)=>{
     let name=name.to_str().ok_or(MacOsSnapshotAdapterError::InvalidRoot)?;
     if name.is_empty()||name=="."||name==".."{return Err(MacOsSnapshotAdapterError::InvalidRoot)}
     relative_components.push(name.to_owned());
     canonical.push(name);
     seen=true;
    },
    _=>return Err(MacOsSnapshotAdapterError::InvalidRoot),
   }
  }
  if !seen{return Err(MacOsSnapshotAdapterError::InvalidRoot)}
  let relative_path=relative_components.join("/");
  let filesystem_root=File::open("/").map_err(|_|MacOsSnapshotAdapterError::InvalidRoot)?;
  // Resolve the complete absolute path in one operation. O_RESOLVE_BENEATH
  // prevents traversal through a renamed intermediate descriptor; O_NOFOLLOW_ANY
  // rejects symlinks in every component.
  before_open();
  let fd=openat(
   &filesystem_root,
   &relative_path,
   OFlags::RDONLY|OFlags::DIRECTORY|OFlags::CLOEXEC|MACOS_CONFINED_OPEN_FLAGS,
   Mode::empty(),
  ).map_err(|_|MacOsSnapshotAdapterError::InvalidRoot)?;
  let current=File::from(fd);
  let meta=current.metadata().map_err(|_|MacOsSnapshotAdapterError::InvalidRoot)?;
  if !meta.is_dir(){return Err(MacOsSnapshotAdapterError::InvalidRoot)}
  // Capability probe: opening ".." relative to the retained root must be
  // rejected by Darwin's O_RESOLVE_BENEATH with ENOTCAPABLE (107). If the
  // kernel ignores either required flag, this open succeeds or fails with a
  // different error and adapter construction is denied.
  match openat(
   &current,
   "..",
   OFlags::RDONLY|OFlags::DIRECTORY|OFlags::CLOEXEC|MACOS_CONFINED_OPEN_FLAGS,
   Mode::empty(),
  ) {
   Err(error) if error.raw_os_error()==107=>{},
   _=>return Err(MacOsSnapshotAdapterError::InvalidRoot),
  }
  Ok(Self{root:current,root_device:meta.dev(),workspace_id,canonical_root:canonical})
 }
 pub fn root_path(&self)->&Path{&self.canonical_root}
}

// XNU bsd/sys/fcntl.h: O_RESOLVE_BENEATH and O_NOFOLLOW_ANY.
// Keep these raw Darwin flags local: rustix exposes OFlags for openat, but
// does not currently name these newer Darwin-specific flags. Unsupported
// kernels must fail closed; do not fall back to a multi-open component walk.
#[cfg(target_os="macos")]
const MACOS_CONFINED_OPEN_FLAGS: OFlags =
    OFlags::from_bits_retain(0x0000_1000 | 0x2000_0000);

impl MacOsWorkspaceSnapshotAdapter {
    fn capture_with_before_open_hook<F>(
        &self,
        request: &SnapshotCaptureRequest,
        before_open: F,
    ) -> Result<CapturedWorkspaceSnapshot, SnapshotPayloadError>
    where
        F: FnOnce(),
    {
        use std::os::unix::fs::MetadataExt;

        let parts: Vec<&str> = request.relative_path().split('/').collect();
        if parts.is_empty()
            || parts
                .iter()
                .any(|part| part.is_empty() || *part == "." || *part == "..")
        {
            return Err(SnapshotPayloadError::AcquisitionFailed);
        }

        // Resolve the entire relative path from the retained root in one
        // kernel operation. Do not retain an intermediate directory fd:
        // same-volume rename-out of such an fd would preserve its ability to
        // open descendants outside the selected workspace.
        before_open();
        let fd = openat(
            &self.root,
            request.relative_path(),
            OFlags::RDONLY
                | OFlags::CLOEXEC
                | OFlags::NONBLOCK
                | MACOS_CONFINED_OPEN_FLAGS,
            Mode::empty(),
        )
        .map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        let mut file = File::from(fd);

        let before = file
            .metadata()
            .map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        if !before.is_file() {
            return Err(SnapshotPayloadError::InvalidFileType);
        }
        if before.dev() != self.root_device {
            return Err(SnapshotPayloadError::AcquisitionFailed);
        }
        if before.nlink() != 1 {
            return Err(SnapshotPayloadError::HardLinkNotAllowed);
        }

        let limit = MAX_SNAPSHOT_BYTES.min(request.max_bytes());
        if before.len() > limit as u64 {
            return Err(SnapshotPayloadError::LimitExceeded);
        }
        let mut bytes = Vec::with_capacity(before.len() as usize);
        (&mut file)
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        if bytes.len() > limit {
            return Err(SnapshotPayloadError::LimitExceeded);
        }
        if bytes.len() as u64 != before.len() {
            return Err(SnapshotPayloadError::AcquisitionFailed);
        }

        let after = file
            .metadata()
            .map_err(|_| SnapshotPayloadError::AcquisitionFailed)?;
        if !metadata_matches(&before, &after) {
            return Err(SnapshotPayloadError::AcquisitionFailed);
        }

        let identity = format!(
            "dev:{}:ino:{}:captured_len:{}",
            before.dev(),
            before.ino(),
            bytes.len()
        );
        let contract = build_snapshot_contract(
            &self.workspace_id,
            request.relative_path(),
            &identity,
            &bytes,
        )?;
        CapturedWorkspaceSnapshot::new(contract, bytes)
    }
}

impl WorkspaceSnapshotAdapter for MacOsWorkspaceSnapshotAdapter {
    fn capture(
        &self,
        request: &SnapshotCaptureRequest,
    ) -> Result<CapturedWorkspaceSnapshot, SnapshotPayloadError> {
        self.capture_with_before_open_hook(request, || {})
    }
}

#[cfg(test)]
mod tests {
 use super::*;
 use crate::snapshot_payload::SnapshotCaptureRequest;
 use std::os::unix::fs::symlink;
 #[test]
 fn rejects_root_acquisition_if_selected_root_is_renamed_before_confined_open() {
  use std::os::unix::fs::MetadataExt;

  let parent = tempfile::tempdir().unwrap();
  let selected = parent.path().join("selected-workspace");
  let moved = parent.path().join("moved-out-workspace");
  std::fs::create_dir(&selected).unwrap();
  assert_eq!(
   std::fs::metadata(parent.path()).unwrap().dev(),
   std::fs::metadata(&selected).unwrap().dev(),
   "rename-out fixture must stay on the same device",
  );

  let selected_canonical = std::fs::canonicalize(&selected).unwrap();
  let result = MacOsWorkspaceSnapshotAdapter::new_with_before_open_hook(
   &selected_canonical,
   "workspace",
   || std::fs::rename(&selected, &moved).unwrap(),
  );
  assert!(matches!(result, Err(MacOsSnapshotAdapterError::InvalidRoot)));
  assert!(moved.is_dir(), "the fixture must prove the selected root was moved");
 }

 #[test] fn captures_regular_and_empty_files(){
  let d=tempfile::tempdir().unwrap(); std::fs::write(d.path().join("a"),b"macOS capture").unwrap(); std::fs::write(d.path().join("e"),b"").unwrap();
  let a=MacOsWorkspaceSnapshotAdapter::new(std::fs::canonicalize(d.path()).unwrap(),"workspace").unwrap();
  let x=a.capture(&SnapshotCaptureRequest::new("a",64).unwrap()).unwrap(); assert_eq!(x.bytes(),b"macOS capture");
  assert_eq!(crate::snapshot_payload::validate_snapshot_payload(x.snapshot(),x.bytes()),Ok(()));
  assert!(a.capture(&SnapshotCaptureRequest::new("e",1).unwrap()).unwrap().bytes().is_empty());
 }
 #[test] fn rejects_symlinked_root_and_descendant(){
  let p=tempfile::tempdir().unwrap(); let actual=tempfile::tempdir().unwrap(); std::fs::write(actual.path().join("secret"),b"x").unwrap();
  let link=p.path().join("link"); symlink(actual.path(),&link).unwrap();
  assert!(MacOsWorkspaceSnapshotAdapter::new(&link,"w").is_err());
  let w=tempfile::tempdir().unwrap(); symlink(actual.path(),w.path().join("linked")).unwrap();
  let a=MacOsWorkspaceSnapshotAdapter::new(std::fs::canonicalize(w.path()).unwrap(),"w").unwrap();
  assert!(a.capture(&SnapshotCaptureRequest::new("linked/secret",32).unwrap()).is_err());
 }
 #[test]
 fn rejects_same_device_rename_out_before_single_rooted_open() {
  use std::os::unix::fs::MetadataExt;
  let workspace = tempfile::tempdir().unwrap();
  let nested = workspace.path().join("nested");
  std::fs::create_dir(&nested).unwrap();
  std::fs::write(nested.join("sentinel.txt"), b"outside sentinel").unwrap();

  let adapter = MacOsWorkspaceSnapshotAdapter::new(
   std::fs::canonicalize(workspace.path()).unwrap(),
   "workspace",
  ).unwrap();
  let request = SnapshotCaptureRequest::new("nested/sentinel.txt", 64).unwrap();

  // First prove this runner/kernel accepts the required Darwin open flags.
  assert_eq!(adapter.capture(&request).unwrap().bytes(), b"outside sentinel");

  let moved = workspace.path().with_file_name(format!(
   "{}-moved-out",
   workspace.path().file_name().unwrap().to_string_lossy(),
  ));
  assert_eq!(
   std::fs::metadata(workspace.path()).unwrap().dev(),
   std::fs::metadata(moved.parent().unwrap()).unwrap().dev(),
  );

  // The old component walk acquired the nested directory before this
  // synchronization point, so moving that retained descriptor's directory
  // here let the later openat read the sentinel outside the root. The new
  // path acquires no intermediate descriptor: the whole path is resolved
  // from the root fd after the move and must fail closed.
  let result = adapter.capture_with_before_open_hook(&request, || {
   std::fs::rename(&nested, &moved).unwrap();
  });
  assert!(matches!(result, Err(SnapshotPayloadError::AcquisitionFailed)));
  assert_eq!(
   std::fs::read(moved.join("sentinel.txt")).unwrap(),
   b"outside sentinel",
  );
 }
 #[test]
 fn rejects_symlinked_intermediate_component() {
  use std::os::unix::fs::symlink;

  let workspace = tempfile::tempdir().unwrap();
  let outside = tempfile::tempdir().unwrap();
  std::fs::write(outside.path().join("sentinel.txt"), b"outside sentinel").unwrap();
  symlink(outside.path(), workspace.path().join("nested")).unwrap();

  let adapter = MacOsWorkspaceSnapshotAdapter::new(
   std::fs::canonicalize(workspace.path()).unwrap(),
   "workspace",
  ).unwrap();
  let request = SnapshotCaptureRequest::new("nested/sentinel.txt", 64).unwrap();
  let result = adapter.capture(&request);
  assert!(matches!(result, Err(SnapshotPayloadError::AcquisitionFailed)));
  assert_eq!(
   std::fs::read(outside.path().join("sentinel.txt")).unwrap(),
   b"outside sentinel",
  );
 }
 #[test] fn rejects_hard_links_directories_and_over_limit(){
  let w=tempfile::tempdir().unwrap(); std::fs::create_dir(w.path().join("dir")).unwrap();
  std::fs::write(w.path().join("large"),b"12345").unwrap(); std::fs::write(w.path().join("origin"),b"shared").unwrap();
  std::fs::hard_link(w.path().join("origin"),w.path().join("alias")).unwrap();
  let a=MacOsWorkspaceSnapshotAdapter::new(std::fs::canonicalize(w.path()).unwrap(),"w").unwrap();
  assert!(matches!(a.capture(&SnapshotCaptureRequest::new("dir",64).unwrap()),Err(SnapshotPayloadError::InvalidFileType)));
  assert!(matches!(a.capture(&SnapshotCaptureRequest::new("large",4).unwrap()),Err(SnapshotPayloadError::LimitExceeded)));
  assert!(matches!(a.capture(&SnapshotCaptureRequest::new("alias",64).unwrap()),Err(SnapshotPayloadError::HardLinkNotAllowed)));
 }
 #[test]
 fn rejects_parent_components_and_filesystem_root_as_workspace_root() {
  assert!(MacOsWorkspaceSnapshotAdapter::new("/", "workspace").is_err());
  assert!(MacOsWorkspaceSnapshotAdapter::new("/tmp/../etc", "workspace").is_err());
 }

 #[test] fn rejects_missing_and_relative_roots(){
  let w=tempfile::tempdir().unwrap(); let a=MacOsWorkspaceSnapshotAdapter::new(std::fs::canonicalize(w.path()).unwrap(),"w").unwrap();
  assert_eq!(a.capture(&SnapshotCaptureRequest::new("missing",64).unwrap()),Err(SnapshotPayloadError::AcquisitionFailed));
  assert!(MacOsWorkspaceSnapshotAdapter::new("relative/path","w").is_err());
  assert!(MacOsWorkspaceSnapshotAdapter::new(std::fs::canonicalize(w.path()).unwrap()," ").is_err());
 }
 #[test] fn metadata_comparison_detects_mutation(){
  let d=tempfile::tempdir().unwrap(); let p=d.path().join("x"); std::fs::write(&p,b"before").unwrap();
  let before=std::fs::metadata(&p).unwrap(); std::fs::write(&p,b"after and longer").unwrap();
  assert!(!metadata_matches(&before,&std::fs::metadata(&p).unwrap()));
 }
}
