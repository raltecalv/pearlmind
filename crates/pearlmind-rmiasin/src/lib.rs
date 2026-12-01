//! RMIASIN Schema 0300 Identity Spine & Invite Tree Verification.

pub const RMIASIN_SCHEMA_VERSION: &str = "0300";
pub const INVITE_BATCH_CAP: u16 = 256;
pub const MAX_INVITE_TOTAL_PER_ENTITY: u16 = 3584;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmiasinIdentityHeader {
    pub schema_version: &'static str,
    pub entity_sequence: u64,
    pub hmac_sha256_seal_hex: String,
    pub issued_invites: u16,
}

impl RmiasinIdentityHeader {
    pub fn can_issue_invite(&self) -> bool {
        self.schema_version == RMIASIN_SCHEMA_VERSION
            && self.issued_invites < INVITE_BATCH_CAP
            && !self.hmac_sha256_seal_hex.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_256_invite_batch_cap() {
        let id = RmiasinIdentityHeader {
            schema_version: RMIASIN_SCHEMA_VERSION,
            entity_sequence: 1,
            hmac_sha256_seal_hex: "0300-verified-seal".to_string(),
            issued_invites: INVITE_BATCH_CAP,
        };
        assert!(!id.can_issue_invite());
    }
}
