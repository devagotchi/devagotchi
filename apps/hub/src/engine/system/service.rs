//! The clock in Unix seconds and random bytes from the operating system.

use std::time::{SystemTime, UNIX_EPOCH};

/// Now, in seconds from 1970-01-01 (UTC).
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// `N` bytes nobody can guess, for ids and secrets.
pub fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).expect("operating system random source");
    bytes
}
