//! The sha256 of bytes as tehas writes it: 64 lower-case hex digits.
//!
//! The copy of `console/core/src/sum.rs` at the revision `crates/PROVENANCE` names.

use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
