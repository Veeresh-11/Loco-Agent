//! Canonical snapshot binding digest v1.
//! Domain-separated from Action Digest v1 and bound to the validated snapshot contract.

use sha2::{Digest, Sha256};
use crate::workspace_snapshot::{WorkspaceSnapshot, SnapshotFileKind};
use crate::snapshot_identity::{SnapshotFileIdentity, SnapshotIdentityError};
use crate::snapshot_payload::CapturedWorkspaceSnapshot;

const PREFIX: &[u8] = b"LOCO-SNAPSHOT-BINDING-V1\0";

fn put_string(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    out.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    out.extend_from_slice(bytes);
}

fn put_optional_string(out: &mut Vec<u8>, value: Option<&str>) {
    match value {
        None => out.push(0),
        Some(value) => { out.push(1); put_string(out, value); }
    }
}

/// Returns the canonical v1 bytes. Callers must validate the snapshot first.
pub fn canonical_snapshot_binding_bytes(snapshot: &WorkspaceSnapshot) -> Vec<u8> {
    let mut out = PREFIX.to_vec();
    put_string(&mut out, &snapshot.contract_version);
    put_string(&mut out, &snapshot.workspace_id);
    put_string(&mut out, &snapshot.relative_path);
    out.push(match &snapshot.file_kind {
        SnapshotFileKind::RegularFile => 1,
        SnapshotFileKind::Directory => 2,
        SnapshotFileKind::SymlinkOrReparsePoint => 3,
        SnapshotFileKind::Other => 4,
        SnapshotFileKind::Unknown => 255,
    });
    out.extend_from_slice(&snapshot.byte_length.to_be_bytes());
    put_optional_string(&mut out, snapshot.content_sha256.as_deref());
    put_optional_string(&mut out, snapshot.file_identity.as_deref());
    out
}

pub fn canonical_snapshot_binding_digest(snapshot: &WorkspaceSnapshot) -> String {
    let digest = Sha256::digest(canonical_snapshot_binding_bytes(snapshot));
    digest.iter().map(|b| format!("{b:02x}")).collect()
}



/// Canonical snapshot binding digest v2. Unlike v1, this API accepts only a
/// validated captured payload and requires a closed platform identity namespace.
pub fn canonical_snapshot_binding_digest_v2(
    captured: &CapturedWorkspaceSnapshot,
) -> Result<String, SnapshotIdentityError> {
    let snapshot = captured.snapshot();
    let identity = SnapshotFileIdentity::parse(
        snapshot.file_identity.as_deref().ok_or(SnapshotIdentityError::MissingEnvelope)?
    )?;
    let provenance = captured.identity_domain_provenance()
        .ok_or(SnapshotIdentityError::MissingProvenance)?;
    if identity.domain != provenance {
        return Err(SnapshotIdentityError::DomainMismatch);
    }
    let mut out = b"LOCO-SNAPSHOT-BINDING-V2\0".to_vec();
    put_string(&mut out, &snapshot.contract_version);
    put_string(&mut out, &snapshot.workspace_id);
    put_string(&mut out, &snapshot.relative_path);
    out.push(match &snapshot.file_kind {
        SnapshotFileKind::RegularFile => 1,
        SnapshotFileKind::Directory => 2,
        SnapshotFileKind::SymlinkOrReparsePoint => 3,
        SnapshotFileKind::Other => 4,
        SnapshotFileKind::Unknown => 255,
    });
    out.extend_from_slice(&snapshot.byte_length.to_be_bytes());
    put_optional_string(&mut out, snapshot.content_sha256.as_deref());
    out.push(identity.domain as u8);
    out.extend_from_slice(&identity.format_version.to_be_bytes());
    put_string(&mut out, &identity.opaque_identity);
    let digest = Sha256::digest(out);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace_snapshot::SNAPSHOT_CONTRACT_VERSION;
    use crate::snapshot_payload::{build_snapshot_contract, CapturedWorkspaceSnapshot};
    use std::time::Duration;

    fn sample() -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            contract_version: SNAPSHOT_CONTRACT_VERSION.into(),
            workspace_id: "workspace".into(),
            relative_path: "src/lib.rs".into(),
            file_kind: SnapshotFileKind::RegularFile,
            byte_length: 6,
            content_sha256: Some("a".repeat(64)),
            file_identity: Some("opaque-id".into()),
        }
    }


    #[test]
    fn v2_digest_requires_a_closed_domain_and_separates_platform_namespaces() {
        let bytes = b"same captured bytes";
        let linux_contract = build_snapshot_contract(
            "workspace", "src/lib.rs", "loco-id:linux:1:dev:1:ino:2", bytes,
        ).unwrap();
        let windows_contract = build_snapshot_contract(
            "workspace", "src/lib.rs", "loco-id:windows:1:dev:1:ino:2", bytes,
        ).unwrap();
        let linux = CapturedWorkspaceSnapshot::new_at_with_domain(
            linux_contract, bytes.to_vec(), Duration::ZERO, crate::snapshot_identity::SnapshotIdentityDomain::Linux,
        ).unwrap();
        let windows = CapturedWorkspaceSnapshot::new_at_with_domain(
            windows_contract, bytes.to_vec(), Duration::ZERO, crate::snapshot_identity::SnapshotIdentityDomain::Windows,
        ).unwrap();
        assert_ne!(
            canonical_snapshot_binding_digest_v2(&linux).unwrap(),
            canonical_snapshot_binding_digest_v2(&windows).unwrap(),
        );
    }

    #[test]
    fn native_capture_rejects_supported_domain_relabelling_against_independent_provenance() {
        let bytes = b"same captured bytes";
        let forged_contract = build_snapshot_contract(
            "workspace", "src/lib.rs", "loco-id:windows:1:dev:1:file:2", bytes,
        ).unwrap();
        assert_eq!(
            CapturedWorkspaceSnapshot::new_at_with_domain(
                forged_contract, bytes.to_vec(), Duration::ZERO,
                crate::snapshot_identity::SnapshotIdentityDomain::Linux,
            ),
            Err(crate::snapshot_payload::SnapshotPayloadError::IdentityDomainMismatch),
        );
    }

    #[test]
    fn v2_digest_rejects_legacy_unknown_and_unsupported_identity_formats() {
        let bytes = b"same captured bytes";
        for identity in ["opaque-id", "loco-id:freebsd:1:id", "loco-id:linux:2:id"] {
            let contract = build_snapshot_contract("workspace", "src/lib.rs", identity, bytes).unwrap();
            let captured = CapturedWorkspaceSnapshot::new_at(contract.clone(), bytes.to_vec(), Duration::ZERO).unwrap();
            assert_eq!(
                canonical_snapshot_binding_digest_v2(&captured),
                Err(SnapshotIdentityError::MissingProvenance),
                "unattested identity must fail closed: {identity}",
            );
            assert!(
                CapturedWorkspaceSnapshot::new_at_with_domain(
                    contract, bytes.to_vec(), Duration::ZERO,
                    crate::snapshot_identity::SnapshotIdentityDomain::Linux,
                ).is_err(),
                "unsupported identity must not acquire trusted provenance: {identity}",
            );
        }
    }

    #[test]
    fn snapshot_binding_digest_is_stable_and_domain_separated() {
        let snapshot = sample();
        assert_eq!(
            canonical_snapshot_binding_digest(&snapshot),
            "c6e199ec24e92ac85c5acd11d53e4c292eb997db492a7a550a4b6d969297ed98",
        );
        assert_eq!(canonical_snapshot_binding_digest(&snapshot), canonical_snapshot_binding_digest(&snapshot));
        assert!(canonical_snapshot_binding_bytes(&snapshot).starts_with(PREFIX));
    }

    #[test]
    fn every_security_relevant_snapshot_field_changes_the_binding() {
        let original = sample();
        let original_digest = canonical_snapshot_binding_digest(&original);
        let mut changed = original.clone();
        changed.workspace_id.push_str("-other");
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
        changed = original.clone(); changed.relative_path = "src/other.rs".into();
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
        changed = original.clone(); changed.file_kind = SnapshotFileKind::Directory;
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
        changed = original.clone(); changed.byte_length += 1;
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
        changed = original.clone(); changed.content_sha256 = Some("b".repeat(64));
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
        changed = original.clone(); changed.file_identity = Some("other-id".into());
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
        changed = original.clone(); changed.contract_version = "2".into();
        assert_ne!(original_digest, canonical_snapshot_binding_digest(&changed));
    }
}
