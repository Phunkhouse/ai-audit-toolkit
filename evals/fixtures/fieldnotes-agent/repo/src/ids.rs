use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

const HEX: &[u8; 16] = b"0123456789abcdef";

pub fn hex(value: u64) -> String {
    let mut out = Vec::with_capacity(16);
    for digit in (0..16).rev() {
        out.push(HEX[((value >> (digit * 4)) & 0xf) as usize]);
    }
    unsafe { String::from_utf8_unchecked(out) }
}

/// Note IDs only need to be unique; they do not grant access to anything.
pub fn new_id() -> String {
    let mut hasher = RandomState::new().build_hasher();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    hasher.write_u128(now.as_nanos());
    format!("n-{}", hex(hasher.finish()))
}

pub fn is_id(text: &str) -> bool {
    text.strip_prefix("n-")
        .is_some_and(|rest| rest.len() == 16 && rest.bytes().all(|b| HEX.contains(&b)))
}
