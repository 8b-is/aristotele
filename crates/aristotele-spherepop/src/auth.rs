//! 4-rung capability tokens separating policy authorization from execution reasons.
//!
//! [`verify_capability`] checks local token MAC integrity, requested capability rung,
//! scope hash, and optional unix-epoch expiration. It does not prove execution correctness
//! or prevent cross-invocation replay without an external nonce ledger.

use crate::blake3::{ct_eq_24, hash_24, keyed_mac_24};

/// Four-rung privilege ladder for tool and network side effects.
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CapabilityRung {
    /// Pure read-only local status, audit verification, and O(1) Engram probes.
    Rung0ReadOnly = 0,
    /// Read-only inspection within the jailed workspace root.
    Rung1WorkspaceRead = 1,
    /// Execution of workspace compute probes, bounded subprocesses, or local MCP tools.
    Rung2ToolExec = 2,
    /// Outbound HTTP calls to cooperative LLM providers or network peers.
    Rung3ExternalNet = 3,
}

impl CapabilityRung {
    #[inline]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Rung0ReadOnly),
            1 => Some(Self::Rung1WorkspaceRead),
            2 => Some(Self::Rung2ToolExec),
            3 => Some(Self::Rung3ExternalNet),
            _ => None,
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rung0ReadOnly => "Rung0ReadOnly",
            Self::Rung1WorkspaceRead => "Rung1WorkspaceRead",
            Self::Rung2ToolExec => "Rung2ToolExec",
            Self::Rung3ExternalNet => "Rung3ExternalNet",
        }
    }
}

/// Reason a tool or worker action was deterministically rejected via `SpherepopOp::Refuse`.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AuthRefusal {
    InsufficientRung {
        required: CapabilityRung,
        granted: CapabilityRung,
    },
    ScopeMismatch,
    Expired {
        now_epoch_s: u64,
        expires_epoch_s: u64,
    },
    InvalidMac,
}

impl AuthRefusal {
    pub const fn reason_str(self) -> &'static str {
        match self {
            Self::InsufficientRung { .. } => "insufficient capability rung",
            Self::ScopeMismatch => "capability scope mismatch",
            Self::Expired { .. } => "capability token expired",
            Self::InvalidMac => "invalid capability witness MAC",
        }
    }
}

/// Signed local capability token gating tool and network rung checks.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct CapabilityToken {
    pub nonce: u64,
    pub max_rung: CapabilityRung,
    pub scope_hash: [u8; 24],
    pub expires_epoch_s: u64,
    pub mac: [u8; 24],
}

fn token_signing_payload(
    nonce: u64,
    max_rung: CapabilityRung,
    scope_hash: &[u8; 24],
    expires_epoch_s: u64,
) -> [u8; 41] {
    let mut msg = [0u8; 41];
    msg[..8].copy_from_slice(&nonce.to_le_bytes());
    msg[8] = max_rung as u8;
    msg[9..33].copy_from_slice(scope_hash);
    msg[33..41].copy_from_slice(&expires_epoch_s.to_le_bytes());
    msg
}

/// Mint a signed capability token for `scope` (use `b"*"` for wildcard session scope).
pub fn mint_capability(
    secret: &[u8; 32],
    nonce: u64,
    max_rung: CapabilityRung,
    scope: &[u8],
    expires_epoch_s: u64,
) -> CapabilityToken {
    let scope_hash = hash_24(scope);
    let payload = token_signing_payload(nonce, max_rung, &scope_hash, expires_epoch_s);
    let mac = keyed_mac_24(secret, &payload);
    CapabilityToken {
        nonce,
        max_rung,
        scope_hash,
        expires_epoch_s,
        mac,
    }
}

/// Deterministically validate a capability token against rung, scope, expiry, and MAC.
pub fn verify_capability(
    secret: &[u8; 32],
    token: &CapabilityToken,
    required_rung: CapabilityRung,
    scope: &[u8],
    now_epoch_s: u64,
) -> Result<(), AuthRefusal> {
    let payload = token_signing_payload(
        token.nonce,
        token.max_rung,
        &token.scope_hash,
        token.expires_epoch_s,
    );
    let expected_mac = keyed_mac_24(secret, &payload);
    if !ct_eq_24(&token.mac, &expected_mac) {
        return Err(AuthRefusal::InvalidMac);
    }
    if token.expires_epoch_s != 0 && now_epoch_s > token.expires_epoch_s {
        return Err(AuthRefusal::Expired {
            now_epoch_s,
            expires_epoch_s: token.expires_epoch_s,
        });
    }
    if token.max_rung < required_rung {
        return Err(AuthRefusal::InsufficientRung {
            required: required_rung,
            granted: token.max_rung,
        });
    }
    let wildcard_hash = hash_24(b"*");
    let required_scope_hash = hash_24(scope);
    if !ct_eq_24(&token.scope_hash, &wildcard_hash)
        && !ct_eq_24(&token.scope_hash, &required_scope_hash)
    {
        return Err(AuthRefusal::ScopeMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_ladder_and_refusals() {
        let secret = [0x7Bu8; 32];
        let tok = mint_capability(
            &secret,
            1,
            CapabilityRung::Rung1WorkspaceRead,
            b"read_file",
            1_900_000_000,
        );
        assert!(
            verify_capability(
                &secret,
                &tok,
                CapabilityRung::Rung1WorkspaceRead,
                b"read_file",
                1_800_000_000
            )
            .is_ok()
        );
        assert_eq!(
            verify_capability(
                &secret,
                &tok,
                CapabilityRung::Rung2ToolExec,
                b"read_file",
                1_800_000_000
            ),
            Err(AuthRefusal::InsufficientRung {
                required: CapabilityRung::Rung2ToolExec,
                granted: CapabilityRung::Rung1WorkspaceRead,
            })
        );
        assert_eq!(
            verify_capability(
                &secret,
                &tok,
                CapabilityRung::Rung1WorkspaceRead,
                b"other_tool",
                1_800_000_000
            ),
            Err(AuthRefusal::ScopeMismatch)
        );
        assert_eq!(
            verify_capability(
                &secret,
                &tok,
                CapabilityRung::Rung1WorkspaceRead,
                b"read_file",
                1_900_000_001
            ),
            Err(AuthRefusal::Expired {
                now_epoch_s: 1_900_000_001,
                expires_epoch_s: 1_900_000_000,
            })
        );

        let mut tampered = tok;
        tampered.max_rung = CapabilityRung::Rung3ExternalNet;
        assert_eq!(
            verify_capability(
                &secret,
                &tampered,
                CapabilityRung::Rung0ReadOnly,
                b"read_file",
                1_800_000_000
            ),
            Err(AuthRefusal::InvalidMac)
        );
    }
}
