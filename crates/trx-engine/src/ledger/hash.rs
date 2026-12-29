use sha2::{Digest, Sha256};

pub type LogHash = [u8; 32];

pub(super) fn first_hash(data: &[u8]) -> LogHash {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// `next_hash` is always 32 bytes, so the boundary between it and `data` is unambiguous.
pub(super) fn next_hash(prev_hash: &LogHash, data: &[u8]) -> LogHash {
    let mut hasher = Sha256::new();
    hasher.update(prev_hash);
    hasher.update(data);
    hasher.finalize().into()
}
