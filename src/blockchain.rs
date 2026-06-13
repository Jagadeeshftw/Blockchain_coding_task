//! Blockchain module.
//!
//! Manages the ordered chain of [`Block`]s, including creation of the genesis
//! block, appending new blocks, validating the chain's integrity, and a helper
//! used to demonstrate tamper detection.

use crate::block::Block;
use chrono::Utc;

/// An in-memory blockchain: an ordered list of blocks.
#[derive(Debug)]
pub struct Blockchain {
    /// All blocks, from the genesis block (`blocks[0]`) onward.
    pub blocks: Vec<Block>,
}

impl Blockchain {
    /// Create a new blockchain, automatically seeded with the genesis block.
    pub fn new() -> Self {
        let mut chain = Blockchain { blocks: Vec::new() };
        chain.create_genesis_block();
        chain
    }

    /// Create the very first block of the chain.
    ///
    /// The genesis block has index `0` and, since there is no prior block, a
    /// `previous_hash` of `"0"`.
    fn create_genesis_block(&mut self) {
        let genesis = Block::new(
            0,
            Utc::now().to_rfc3339(),
            String::from("Genesis Block"),
            String::from("0"),
        );
        self.blocks.push(genesis);
    }

    /// Return a reference to the most recently added block.
    ///
    /// The chain always contains at least the genesis block, so this never
    /// fails in practice.
    pub fn latest_block(&self) -> &Block {
        self.blocks
            .last()
            .expect("blockchain always contains at least the genesis block")
    }

    /// Append a new block carrying `data` to the end of the chain.
    ///
    /// The new block's `previous_hash` is set to the current tip's hash, which
    /// is what links it to the rest of the chain.
    pub fn add_block(&mut self, data: String) {
        let previous = self.latest_block();
        let block = Block::new(
            previous.index + 1,
            Utc::now().to_rfc3339(),
            data,
            previous.hash.clone(),
        );
        self.blocks.push(block);
    }

    /// Validate the integrity of the entire chain.
    ///
    /// Two properties are checked for every block:
    /// 1. its stored `hash` must equal a fresh recalculation of its contents
    ///    (detects modified data), and
    /// 2. its `previous_hash` must equal the hash of the block before it
    ///    (detects a broken or reordered chain).
    ///
    /// Returns `Ok(())` when the chain is valid, or `Err` with a human-readable
    /// description of the first problem encountered.
    pub fn is_valid(&self) -> Result<(), String> {
        for i in 0..self.blocks.len() {
            let current = &self.blocks[i];

            // 1. The stored hash must match what the contents hash to now.
            let recalculated = Block::calculate_hash(
                current.index,
                &current.timestamp,
                &current.data,
                &current.previous_hash,
            );
            if current.hash != recalculated {
                return Err(format!(
                    "Block {} has an invalid hash — its data appears to have been tampered with.",
                    current.index
                ));
            }

            // 2. Every block after genesis must point at the real previous block.
            if i > 0 {
                let previous = &self.blocks[i - 1];
                if current.previous_hash != previous.hash {
                    return Err(format!(
                        "Block {} does not correctly reference block {} (broken chain link).",
                        current.index, previous.index
                    ));
                }
            }
        }
        Ok(())
    }

    /// Overwrite a block's data *without* recomputing its hash.
    ///
    /// This deliberately leaves the block in an inconsistent state and exists
    /// only to demonstrate that [`is_valid`](Self::is_valid) detects tampering.
    /// Returns an error if `index` is out of range.
    pub fn tamper_block(&mut self, index: usize, new_data: String) -> Result<(), String> {
        match self.blocks.get_mut(index) {
            Some(block) => {
                block.data = new_data;
                Ok(())
            }
            None => Err(format!("No block exists at index {index}.")),
        }
    }
}

impl Default for Blockchain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_chain_has_genesis_block() {
        let chain = Blockchain::new();
        assert_eq!(chain.blocks.len(), 1);
        let genesis = &chain.blocks[0];
        assert_eq!(genesis.index, 0);
        assert_eq!(genesis.previous_hash, "0");
        assert_eq!(genesis.data, "Genesis Block");
    }

    #[test]
    fn adding_blocks_links_and_indexes_them() {
        let mut chain = Blockchain::new();
        chain.add_block("X sent 100 tokens to Y".into());
        chain.add_block("Y sent 50 tokens to Z".into());

        assert_eq!(chain.blocks.len(), 3);
        assert_eq!(chain.blocks[1].index, 1);
        assert_eq!(chain.blocks[2].index, 2);
        // Each block points at the previous block's hash.
        assert_eq!(chain.blocks[1].previous_hash, chain.blocks[0].hash);
        assert_eq!(chain.blocks[2].previous_hash, chain.blocks[1].hash);
    }

    #[test]
    fn valid_chain_passes_validation() {
        let mut chain = Blockchain::new();
        chain.add_block("a".into());
        chain.add_block("b".into());
        assert!(chain.is_valid().is_ok());
    }

    #[test]
    fn tampering_with_data_is_detected() {
        let mut chain = Blockchain::new();
        chain.add_block("X sent 100 tokens to Y".into());
        chain.add_block("Y sent 50 tokens to Z".into());

        // Tamper with block 1's data without updating its hash.
        chain
            .tamper_block(1, "X sent 1000000 tokens to Y".into())
            .unwrap();

        let result = chain.is_valid();
        assert!(result.is_err(), "tampered chain must be reported invalid");
    }

    #[test]
    fn tamper_block_rejects_out_of_range_index() {
        let mut chain = Blockchain::new();
        assert!(chain.tamper_block(99, "x".into()).is_err());
    }
}
