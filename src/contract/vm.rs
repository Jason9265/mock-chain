//! Smart contract virtual machine

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VMError {
    #[error("Execution error: {0}")]
    ExecutionError(String),
    #[error("Out of gas")]
    OutOfGas,
    #[error("Invalid contract")]
    InvalidContract,
    #[error("Stack overflow")]
    StackOverflow,
    #[error("Call stack overflow")]
    CallStackOverflow,
}

/// Contract account
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub address: String,
    pub code: Vec<u8>,
    pub storage: HashMap<String, Vec<u8>>,
    pub balance: u64,
}

impl Contract {
    pub fn new(address: String, code: Vec<u8>) -> Self {
        Contract {
            address,
            code,
            storage: HashMap::new(),
            balance: 0,
        }
    }
}

/// VM execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub output: Vec<u8>,
    pub gas_used: u64,
    pub logs: Vec<LogEntry>,
}

/// Log entry from contract execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub address: String,
    pub topics: Vec<Vec<u8>>,
    pub data: Vec<u8>,
}

/// Simple WASM-like VM (simplified for demonstration)
pub struct VM {
    contracts: HashMap<String, Contract>,
    gas_limit: u64,
}

impl VM {
    pub fn new() -> Self {
        VM {
            contracts: HashMap::new(),
            gas_limit: 1_000_000, // 1 million gas
        }
    }

    /// Deploy a contract
    pub fn deploy(&mut self, address: String, code: Vec<u8>) -> Result<String, VMError> {
        let contract = Contract::new(address.clone(), code);
        self.contracts.insert(address.clone(), contract);
        Ok(address)
    }

    /// Call a contract
    pub fn call(&mut self, contract_addr: &str, input: &[u8]) -> Result<ExecutionResult, VMError> {
        let contract = self.contracts.get(contract_addr)
            .ok_or(VMError::InvalidContract)?;

        // Simplified execution: just return success with input as output
        // In a real implementation, this would execute WASM bytecode
        let result = ExecutionResult {
            success: true,
            output: input.to_vec(),
            gas_used: 1000,
            logs: vec![],
        };

        Ok(result)
    }

    /// Get contract
    pub fn get_contract(&self, address: &str) -> Option<&Contract> {
        self.contracts.get(address)
    }

    /// Set contract storage
    pub fn set_storage(&mut self, contract_addr: &str, key: &str, value: Vec<u8>) -> Result<(), VMError> {
        let contract = self.contracts.get_mut(contract_addr)
            .ok_or(VMError::InvalidContract)?;
        contract.storage.insert(key.to_string(), value);
        Ok(())
    }

    /// Get contract storage
    pub fn get_storage(&self, contract_addr: &str, key: &str) -> Option<Vec<u8>> {
        self.contracts.get(contract_addr)
            .and_then(|c| c.storage.get(key).cloned())
    }

    /// Get all contract addresses
    pub fn get_contract_addresses(&self) -> Vec<String> {
        self.contracts.keys().cloned().collect()
    }
}

/// Thread-safe VM wrapper
pub type SharedVM = Arc<RwLock<VM>>;

pub fn new_vm() -> SharedVM {
    Arc::new(RwLock::new(VM::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vm_deploy() {
        let mut vm = VM::new();
        let result = vm.deploy("contract1".to_string(), vec![0, 1, 2, 3]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_vm_call() {
        let mut vm = VM::new();
        vm.deploy("contract1".to_string(), vec![]).unwrap();
        let result = vm.call("contract1", b"test input");
        assert!(result.is_ok());
    }
}