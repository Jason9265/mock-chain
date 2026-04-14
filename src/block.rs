//! Block structure for the blockchain

use serde::{Deserialize, Serialize};
use crate::crypto::hash::{sha256, double_sha256, random_hash};
use chrono::{DateTime, Utc};

/// Block header structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub version: u32,
    pub previous_block_hash: [u8; 32],
    pub merkle_root: [u8; 32],
    pub timestamp: DateTime<Utc>,
    pub difficulty_target: u32,
    pub nonce: u64,
    pub block_number: u64,
}

/// Block structure containing header and transactions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
}

impl Block {
    /// Create a new block with given transactions
    pub fn new(transactions: Vec<Transaction>, previous_hash: [u8; 32], block_number: u64) -> Self {
        let merkle_root = Self::compute_merkle_root(&transactions);
        let header = BlockHeader {
            version: 1,
            previous_block_hash: previous_hash,
            merkle_root,
            timestamp: Utc::now(),
            difficulty_target: 0x1d00ffff, // Bitcoin default
            nonce: 0,
            block_number,
        };

        Block {
            header,
            transactions,
        }
    }

    /// Compute the hash of the block header
    pub fn hash(&self) -> [u8; 32] {
        let data = serde_json::to_vec(&self.header).unwrap();
        double_sha256(&data)
    }

    /// Compute Merkle root from transactions
    fn compute_merkle_root(transactions: &[Transaction]) -> [u8; 32] {
        if transactions.is_empty() {
            return random_hash(); // Empty block has random hash
        }

        if transactions.len() == 1 {
            return transactions[0].hash();
        }

        // Compute transaction hashes
        let mut hashes: Vec<[u8; 32]> = transactions.iter().map(|tx| tx.hash()).collect();

        // Build Merkle tree bottom-up
        while hashes.len() > 1 {
            if hashes.len() % 2 == 1 {
                hashes.push(hashes.last().unwrap().clone());
            }

            let mut next_level = Vec::new();
            for chunk in hashes.chunks(2) {
                let combined = [chunk[0].as_slice(), chunk[1].as_slice()].concat();
                next_level.push(double_sha256(&combined));
            }
            hashes = next_level;
        }

        hashes[0]
    }

    /// Mine the block (simple PoW for demonstration)
    pub fn mine(&mut self, difficulty: u32) {
        let target = u32::MAX >> difficulty;
        let mut nonce = 0u64;

        loop {
            self.header.nonce = nonce;
            let hash = self.hash();
            let hash_u32 = u32::from_le_bytes([hash[0], hash[1], hash[2], hash[3]]);

            if hash_u32 < target {
                break;
            }
            nonce += 1;
        }
    }

    /// Validate the block
    pub fn validate(&self, previous_hash: &[u8; 32]) -> bool {
        // Check previous hash
        if &self.header.previous_block_hash != previous_hash {
            return false;
        }

        // Verify Merkle root
        let computed_merkle = Self::compute_merkle_root(&self.transactions);
        if computed_merkle != self.header.merkle_root {
            return false;
        }

        // Validate all transactions
        for tx in &self.transactions {
            if !tx.validate() {
                return false;
            }
        }

        true
    }
}

/// Transaction type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TxType {
    /// Regular token transfer
    Transfer,
    /// Data record/evidence (不可篡改数据存证)
    DataRecord,
    /// Product anti-counterfeiting (商品防伪)
    AntiCounterfeit,
}

/// Transaction structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: [u8; 32],
    pub tx_type: TxType,           // 交易类型
    pub inputs: Vec<TxInput>,
    pub outputs: Vec<TxOutput>,
    pub lock_time: u64,
    pub fee: u64,
    // 数据存证/防伪相关字段
    pub data: Option<DataPayload>, // 存证/防伪数据
}

impl Transaction {
    /// Create a new transfer transaction
    pub fn new_transfer(inputs: Vec<TxInput>, outputs: Vec<TxOutput>, fee: u64) -> Self {
        let mut tx = Transaction {
            id: random_hash(),
            tx_type: TxType::Transfer,
            inputs,
            outputs,
            lock_time: 0,
            fee,
            data: None,
        };
        tx.id = tx.hash();
        tx
    }

    /// Create a new data record transaction (数据存证)
    pub fn new_data_record(data: DataPayload) -> Self {
        let mut tx = Transaction {
            id: random_hash(),
            tx_type: TxType::DataRecord,
            inputs: vec![],
            outputs: vec![],
            lock_time: 0,
            fee: 0,
            data: Some(data),
        };
        tx.id = tx.hash();
        tx
    }

    /// Create a new anti-counterfeit transaction (商品防伪)
    pub fn new_anti_counterfeit(data: DataPayload) -> Self {
        let mut tx = Transaction {
            id: random_hash(),
            tx_type: TxType::AntiCounterfeit,
            inputs: vec![],
            outputs: vec![],
            lock_time: 0,
            fee: 0,
            data: Some(data),
        };
        tx.id = tx.hash();
        tx
    }

    /// Legacy constructor for backward compatibility
    pub fn new(inputs: Vec<TxInput>, outputs: Vec<TxOutput>, fee: u64) -> Self {
        Self::new_transfer(inputs, outputs, fee)
    }

    /// Compute transaction hash
    pub fn hash(&self) -> [u8; 32] {
        let data = serde_json::to_vec(self).unwrap();
        double_sha256(&data)
    }

    /// Validate transaction
    pub fn validate(&self) -> bool {
        // Data record and anti-counterfeit transactions don't need inputs/outputs
        match self.tx_type {
            TxType::Transfer => {
                // Check outputs not empty for transfer
                if self.outputs.is_empty() {
                    return false;
                }
                // Check input values > 0 (simplified)
                for input in &self.inputs {
                    if input.previous_output.is_empty() {
                        return false;
                    }
                }
            }
            TxType::DataRecord | TxType::AntiCounterfeit => {
                // Data record must have data payload
                if self.data.is_none() {
                    return false;
                }
            }
        }
        true
    }

    /// Get total input value
    pub fn total_input(&self) -> u64 {
        self.inputs.iter().map(|i| i.value).sum()
    }

    /// Get total output value
    pub fn total_output(&self) -> u64 {
        self.outputs.iter().map(|o| o.value).sum()
    }
}

/// Data payload for data record and anti-counterfeit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPayload {
    /// Content type: text, json, image, product
    pub content_type: String,
    /// The actual data content
    pub content: String,
    /// Additional metadata (JSON string)
    pub metadata: Option<String>,
    /// Timestamp when record was created
    pub timestamp: DateTime<Utc>,
    /// Creator/issuer address
    pub creator: String,
    /// Optional: previous hash for chaining records
    pub previous_record_hash: Option<String>,
    /// Product specific fields (for anti-counterfeit)
    pub product_info: Option<ProductInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductInfo {
    /// Product unique identifier (SKU, serial number, etc.)
    pub product_id: String,
    /// Product name
    pub product_name: String,
    /// Product price
    pub price: u64,
    /// Product owner
    pub owner: String,
    /// Product location (e.g., warehouse, store address)
    pub location: String,
    /// Issuer address (who registered this product)
    pub issuer: String,
    /// Optional: additional product details (JSON)
    pub details: Option<String>,
}

/// Transaction input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxInput {
    pub previous_output: Vec<u8>, // Previous transaction hash + output index
    pub signature: Vec<u8>,       // ECDSA signature
    pub public_key: Vec<u8>,     // Public key
    pub value: u64,              // Input value
}

/// Transaction output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxOutput {
    pub address: String,  // Recipient address
    pub value: u64,       // Amount
    pub script: Vec<u8>,  // Locking script
}

impl TxOutput {
    pub fn new(address: String, value: u64) -> Self {
        TxOutput {
            address,
            value,
            script: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_creation() {
        let tx = Transaction::new(
            vec![TxInput {
                previous_output: vec![],
                signature: vec![],
                public_key: vec![],
                value: 100,
            }],
            vec![TxOutput::new("test".to_string(), 90)],
            10,
        );

        let block = Block::new(vec![tx], random_hash(), 0);
        assert_eq!(block.header.block_number, 0);
    }

    #[test]
    fn test_merkle_root() {
        let tx = Transaction::new(
            vec![],
            vec![TxOutput::new("test".to_string(), 100)],
            0,
        );
        let block = Block::new(vec![tx], random_hash(), 0);
        assert_eq!(block.header.merkle_root.len(), 32);
    }
}