//! Blockchain chain management

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::path::PathBuf;
use thiserror::Error;

use crate::block::{Block, Transaction, BlockHeader};
use crate::crypto::hash::{double_sha256, random_hash};

#[derive(Error, Debug)]
pub enum ChainError {
    #[error("Block not found")]
    BlockNotFound,
    #[error("Invalid block")]
    InvalidBlock,
    #[error("Chain reorganization failed")]
    ReorgFailed,
    #[error("Database error")]
    DatabaseError(String),
}

/// Blockchain chain state
pub struct Chain {
    blocks: HashMap<[u8; 32], Block>,
    block_hashes: HashMap<u64, [u8; 32]>, // block_number -> block_hash
    best_block_hash: [u8; 32],
    best_block_number: u64,
    genesis_hash: [u8; 32],
}

impl Chain {
    /// Create a new chain with genesis block
    pub fn new() -> Self {
        let genesis_block = Self::create_genesis_block();
        let genesis_hash = genesis_block.hash();

        let mut chain = Chain {
            blocks: HashMap::new(),
            block_hashes: HashMap::new(),
            best_block_hash: genesis_hash,
            best_block_number: 0,
            genesis_hash,
        };

        chain.blocks.insert(genesis_hash, genesis_block);
        chain.block_hashes.insert(0, genesis_hash);

        chain
    }

    /// Create genesis block
    fn create_genesis_block() -> Block {
        let coinbase = Transaction::new(
            vec![],
            vec![crate::block::TxOutput::new(
                "0000000000000000000000000000000000000000".to_string(),
                50_000_000_000, // 50 coins
            )],
            0,
        );

        Block::new(vec![coinbase], random_hash(), 0)
    }

    /// Add a block to the chain
    pub fn add_block(&mut self, block: Block) -> Result<[u8; 32], ChainError> {
        let block_hash = block.hash();

        // Check if block already exists
        if self.blocks.contains_key(&block_hash) {
            return Ok(block_hash);
        }

        // Verify block
        let previous_hash = &block.header.previous_block_hash;
        if !self.blocks.contains_key(previous_hash) {
            return Err(ChainError::BlockNotFound);
        }

        // Validate block
        if !block.validate(previous_hash) {
            return Err(ChainError::InvalidBlock);
        }

        // Add block
        self.blocks.insert(block_hash, block.clone());
        self.block_hashes.insert(block.header.block_number, block_hash);

        // Update best chain
        if block.header.block_number > self.best_block_number {
            self.best_block_hash = block_hash;
            self.best_block_number = block.header.block_number;
        }

        Ok(block_hash)
    }

    /// Get block by hash
    pub fn get_block(&self, hash: &[u8; 32]) -> Option<Block> {
        let mut hash_arr = [0u8; 32];
        hash_arr.copy_from_slice(hash);
        self.blocks.get(&hash_arr).cloned()
    }

    /// Get block by number
    pub fn get_block_by_number(&self, number: u64) -> Option<Block> {
        self.block_hashes.get(&number).and_then(|hash| self.get_block(hash))
    }

    /// Get block header by number
    pub fn get_header(&self, number: u64) -> Option<BlockHeader> {
        self.get_block_by_number(number).map(|b| b.header)
    }

    /// Get the best block
    pub fn get_best_block(&self) -> Option<Block> {
        self.get_block(&self.best_block_hash)
    }

    /// Get current height
    pub fn height(&self) -> u64 {
        self.best_block_number
    }

    /// Get genesis block hash
    pub fn genesis_hash(&self) -> [u8; 32] {
        self.genesis_hash
    }

    /// Get all blocks in range
    pub fn get_blocks_in_range(&self, start: u64, end: u64) -> Vec<Block> {
        let mut blocks = Vec::new();
        for i in start..=end.min(self.best_block_number) {
            if let Some(block) = self.get_block_by_number(i) {
                blocks.push(block);
            }
        }
        blocks
    }
}

/// Thread-safe chain wrapper
pub type SharedChain = Arc<RwLock<Chain>>;

pub fn new_chain() -> SharedChain {
    Arc::new(RwLock::new(Chain::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chain_creation() {
        let chain = Chain::new();
        assert_eq!(chain.height(), 0);
    }

    #[test]
    fn test_add_block() {
        let mut chain = Chain::new();
        let prev_hash = chain.genesis_hash();

        let block = crate::block::Block::new(
            vec![],
            prev_hash,
            1,
        );

        let hash = chain.add_block(block).unwrap();
        assert_eq!(chain.height(), 1);
    }
}