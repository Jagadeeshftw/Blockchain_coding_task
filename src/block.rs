//! Block module.
//!
//! Defines the [`Block`] struct — the fundamental unit of the blockchain — and
//! the SHA-256 hashing logic that secures each block's contents.

use sha2::{Digest, Sha256};

/// A single block in the chain.
///
/// Every block stores the hash of the block before it (`previous_hash`), which
/// is what chains the blocks together and makes the structure tamper-evident.
#[derive(Debug, Clone)]
pub struct Block {
    /// Position of the block in the chain (the genesis block is index `0`).
    pub index: u64,
    /// Creation time, formatted as an RFC 3339 / ISO 8601 UTC string.
    pub timestamp: String,
    /// The payload carried by the block, e.g. `"X sent 100 tokens to Y"`.
    pub data: String,
    /// Hash of the previous block — the link that forms the chain.
    pub previous_hash: String,
    /// SHA-256 hash of this block's own contents.
    pub hash: String,
}

impl Block {
    /// Create a new block and immediately compute its hash from the supplied
    /// fields. The caller provides everything *except* the hash, which is always
    /// derived here so a `Block` can never be constructed with a stale hash.
    pub fn new(index: u64, timestamp: String, data: String, previous_hash: String) -> Self {
        let hash = Block::calculate_hash(index, &timestamp, &data, &previous_hash);
        Block {
            index,
            timestamp,
            data,
            previous_hash,
            hash,
        }
    }

    /// Compute the SHA-256 hash for a block.
    ///
    /// The digest covers the index, timestamp, data, and previous hash, so any
    /// change to *any* of those fields yields a completely different hash. This
    /// is the property that validation later relies on to detect tampering.
    ///
    /// The 32-byte digest is returned as a lowercase hexadecimal string.
    pub fn calculate_hash(index: u64, timestamp: &str, data: &str, previous_hash: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(index.to_string().as_bytes());
        hasher.update(timestamp.as_bytes());
        hasher.update(data.as_bytes());
        hasher.update(previous_hash.as_bytes());
        let digest = hasher.finalize();

        // Hex-encode the raw bytes into a 64-character string.
        digest.iter().map(|byte| format!("{:02x}", byte)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_deterministic() {
        let a = Block::calculate_hash(1, "2024-01-01T00:00:00Z", "hello", "0");
        let b = Block::calculate_hash(1, "2024-01-01T00:00:00Z", "hello", "0");
        assert_eq!(a, b, "same inputs must produce the same hash");
    }

    #[test]
    fn hash_changes_when_data_changes() {
        let a = Block::calculate_hash(1, "2024-01-01T00:00:00Z", "hello", "0");
        let b = Block::calculate_hash(1, "2024-01-01T00:00:00Z", "HELLO", "0");
        assert_ne!(a, b, "changing the data must change the hash");
    }

    #[test]
    fn new_block_stores_its_own_hash() {
        let block = Block::new(1, "t".into(), "data".into(), "prev".into());
        let expected = Block::calculate_hash(1, "t", "data", "prev");
        assert_eq!(block.hash, expected);
    }

    #[test]
    fn hash_is_64_hex_chars() {
        let hash = Block::calculate_hash(0, "t", "d", "0");
        assert_eq!(hash.len(), 64);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
