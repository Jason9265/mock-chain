//! Consensus mechanism for the private blockchain

use std::collections::HashSet;
use std::sync::{Arc, RwLock};
use secp256k1::PublicKey;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use crate::block::Block;
use crate::crypto::hash::public_key_to_address;

/// Consensus type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsensusType {
    ProofOfWork,
    ProofOfAuthority,
    RAFT,
}

/// Validator in PoA consensus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    pub address: String,
    pub public_key: Vec<u8>,
    pub power: u64,
    pub active: bool,
}

impl Validator {
    pub fn new(public_key: PublicKey) -> Self {
        let address = public_key_to_address(&public_key);
        Validator {
            address,
            public_key: public_key.serialize().to_vec(),
            power: 1,
            active: true,
        }
    }
}

/// Consensus configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusConfig {
    pub consensus_type: ConsensusType,
    pub difficulty: u32,
    pub validators: Vec<Validator>,
    pub block_time_ms: u64,
    pub max_block_size: usize,
}

impl Default for ConsensusConfig {
    fn default() -> Self {
        ConsensusConfig {
            consensus_type: ConsensusType::ProofOfAuthority,
            difficulty: 4,
            validators: vec![],
            block_time_ms: 3000,
            max_block_size: 1024 * 1024, // 1MB
        }
    }
}

/// Consensus engine
pub struct Consensus {
    config: ConsensusConfig,
    validators_set: Arc<RwLock<HashSet<String>>>,
}

impl Consensus {
    pub fn new(config: ConsensusConfig) -> Self {
        let validators_set: HashSet<String> = config.validators
            .iter()
            .filter(|v| v.active)
            .map(|v| v.address.clone())
            .collect();

        Consensus {
            config,
            validators_set: Arc::new(RwLock::new(validators_set)),
        }
    }

    /// Check if a validator is authorized
    pub fn is_validator(&self, address: &str) -> bool {
        self.validators_set.read().unwrap().contains(address)
    }

    /// Add a validator
    pub fn add_validator(&mut self, validator: Validator) {
        if validator.active {
            self.validators_set.write().unwrap().insert(validator.address.clone());
        }
        self.config.validators.push(validator);
    }

    /// Remove a validator
    pub fn remove_validator(&mut self, address: &str) {
        self.validators_set.write().unwrap().remove(address);
        if let Some(v) = self.config.validators.iter_mut().find(|v| v.address == address) {
            v.active = false;
        }
    }

    /// Get current validators
    pub fn get_validators(&self) -> Vec<Validator> {
        self.config.validators.iter().cloned().collect()
    }

    /// Propose a new block (PoA)
    pub fn propose_block(&self, proposer: &str) -> bool {
        match self.config.consensus_type {
            ConsensusType::ProofOfAuthority => self.is_validator(proposer),
            ConsensusType::ProofOfWork => true,
            ConsensusType::RAFT => self.is_validator(proposer),
        }
    }

    /// Validate a block
    pub fn validate_block(&self, block: &Block, proposer: &str) -> bool {
        match self.config.consensus_type {
            ConsensusType::ProofOfAuthority => {
                // Check proposer is validator
                self.is_validator(proposer)
            }
            ConsensusType::ProofOfWork => {
                // Simple PoW validation
                let hash = block.hash();
                let target = u32::MAX >> self.config.difficulty;
                let hash_u32 = u32::from_le_bytes([hash[0], hash[1], hash[2], hash[3]]);
                hash_u32 < target
            }
            ConsensusType::RAFT => {
                // RAFT requires leader election
                self.is_validator(proposer)
            }
        }
    }

    /// Get consensus type
    pub fn consensus_type(&self) -> ConsensusType {
        self.config.consensus_type
    }

    /// Get block time
    pub fn block_time(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.config.block_time_ms)
    }
}

/// Block finality
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finality {
    pub block_hash: [u8; 32],
    pub block_number: u64,
    pub validators: Vec<String>,
    pub signatures: Vec<Vec<u8>>,
}

impl Finality {
    pub fn new(block_hash: [u8; 32], block_number: u64) -> Self {
        Finality {
            block_hash,
            block_number,
            validators: vec![],
            signatures: vec![],
        }
    }

    /// Check if finality is reached
    pub fn is_final(&self, validator_count: usize, threshold: f64) -> bool {
        let required = (validator_count as f64 * threshold).ceil() as usize;
        self.signatures.len() >= required
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_poa_consensus() {
        let config = ConsensusConfig::default();
        let consensus = Consensus::new(config);

        // Should not validate without validators
        let block = crate::block::Block::new(
            vec![],
            [0u8; 32],
            0,
        );
        assert!(!consensus.validate_block(&block, ""));
    }
}