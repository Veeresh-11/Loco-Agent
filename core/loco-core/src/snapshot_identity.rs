//! Closed identity namespaces used by snapshot binding digest v2.
//!
//! The legacy snapshot contract stores the adapter identity as an opaque string.
//! V2 accepts only this canonical envelope, so platform identity namespaces and
//! their independent format version are explicit inputs to the approval digest.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SnapshotIdentityDomain {
    Linux = 1,
    MacOs = 2,
    Windows = 3,
}

impl SnapshotIdentityDomain {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::MacOs => "macos",
            Self::Windows => "windows",
        }
    }

}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotIdentityError {
    MissingEnvelope,
    UnknownDomain,
    UnsupportedFormatVersion,
    EmptyOpaqueIdentity,
    MissingProvenance,
    DomainMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotFileIdentity {
    pub domain: SnapshotIdentityDomain,
    pub format_version: u16,
    pub opaque_identity: String,
}

impl SnapshotFileIdentity {
    pub const CURRENT_FORMAT_VERSION: u16 = 1;

    pub fn new(domain: SnapshotIdentityDomain, opaque_identity: impl Into<String>) -> Result<Self, SnapshotIdentityError> {
        let opaque_identity = opaque_identity.into();
        if opaque_identity.trim().is_empty() { return Err(SnapshotIdentityError::EmptyOpaqueIdentity); }
        Ok(Self { domain, format_version: Self::CURRENT_FORMAT_VERSION, opaque_identity })
    }

    /// Canonical legacy-field envelope: loco-id:<domain>:<version>:<opaque>.
    pub fn encode(&self) -> String {
        format!("loco-id:{}:{}:{}", self.domain.as_str(), self.format_version, self.opaque_identity)
    }

    pub fn parse(value: &str) -> Result<Self, SnapshotIdentityError> {
        let mut fields = value.splitn(4, ':');
        if fields.next() != Some("loco-id") { return Err(SnapshotIdentityError::MissingEnvelope); }
        let domain = Self::domain(fields.next().ok_or(SnapshotIdentityError::UnknownDomain)?)
            .ok_or(SnapshotIdentityError::UnknownDomain)?;
        let version_token = fields.next().ok_or(SnapshotIdentityError::UnsupportedFormatVersion)?;
        let version = version_token
            .parse::<u16>()
            .map_err(|_| SnapshotIdentityError::UnsupportedFormatVersion)?;
        // The envelope is canonical, not merely numerically equivalent. Reject
        // alternate spellings (for example "01" or "+1") so one identity has
        // exactly one wire representation.
        if version != Self::CURRENT_FORMAT_VERSION
            || version_token != Self::CURRENT_FORMAT_VERSION.to_string()
        {
            return Err(SnapshotIdentityError::UnsupportedFormatVersion);
        }
        let opaque_identity = fields.next().ok_or(SnapshotIdentityError::EmptyOpaqueIdentity)?;
        if opaque_identity.trim().is_empty() { return Err(SnapshotIdentityError::EmptyOpaqueIdentity); }
        Ok(Self { domain, format_version: version, opaque_identity: opaque_identity.to_owned() })
    }

    fn domain(value: &str) -> Option<SnapshotIdentityDomain> {
        match value {
            "linux" => Some(SnapshotIdentityDomain::Linux),
            "macos" => Some(SnapshotIdentityDomain::MacOs),
            "windows" => Some(SnapshotIdentityDomain::Windows),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_envelope_round_trips_all_closed_domains() {
        for domain in [SnapshotIdentityDomain::Linux, SnapshotIdentityDomain::MacOs, SnapshotIdentityDomain::Windows] {
            let identity = SnapshotFileIdentity::new(domain, "volume:object:42").unwrap();
            assert_eq!(SnapshotFileIdentity::parse(&identity.encode()), Ok(identity));
        }
    }

    #[test]
    fn identity_envelope_rejects_unknown_domain_version_and_legacy_values() {
        assert_eq!(SnapshotFileIdentity::parse("opaque-id"), Err(SnapshotIdentityError::MissingEnvelope));
        assert_eq!(SnapshotFileIdentity::parse("loco-id:freebsd:1:id"), Err(SnapshotIdentityError::UnknownDomain));
        assert_eq!(SnapshotFileIdentity::parse("loco-id:linux:2:id"), Err(SnapshotIdentityError::UnsupportedFormatVersion));
        for noncanonical in [
            "loco-id:linux:01:id",
            "loco-id:linux:+1:id",
            "loco-id:linux: 1:id",
            "loco-id:linux:1 :id",
            "loco-id:linux:65536:id",
        ] {
            assert_eq!(
                SnapshotFileIdentity::parse(noncanonical),
                Err(SnapshotIdentityError::UnsupportedFormatVersion),
                "noncanonical or unsupported version token must be rejected: {noncanonical}",
            );
        }
        assert_eq!(SnapshotFileIdentity::parse("loco-id:linux:1:"), Err(SnapshotIdentityError::EmptyOpaqueIdentity));
    }
}
