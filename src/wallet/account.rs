//! Wallet and account management

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use secp256k1::SecretKey;
use serde::{Deserialize, Serialize};

use crate::crypto::hash::{generate_keypair, public_key_to_address, secret_key_to_address};

/// Account information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub address: String,
    pub balance: u64,
    pub nonce: u64,
    pub code: Vec<u8>, // For smart contract accounts
    pub storage: HashMap<String, Vec<u8>>,
}

impl Account {
    pub fn new(address: String) -> Self {
        Account {
            address,
            balance: 0,
            nonce: 0,
            code: vec![],
            storage: HashMap::new(),
        }
    }

    pub fn new_with_balance(address: String, balance: u64) -> Self {
        Account {
            address,
            balance,
            nonce: 0,
            code: vec![],
            storage: HashMap::new(),
        }
    }

    /// Transfer balance
    pub fn transfer(&mut self, amount: u64) -> bool {
        if self.balance >= amount {
            self.balance -= amount;
            true
        } else {
            false
        }
    }

    /// Receive balance
    pub fn receive(&mut self, amount: u64) {
        self.balance += amount;
    }

    /// Increment nonce
    pub fn increment_nonce(&mut self) {
        self.nonce += 1;
    }
}

/// Wallet containing key pairs and accounts
pub struct Wallet {
    accounts: HashMap<String, Account>,
    keypairs: HashMap<String, SecretKey>,
}

impl Wallet {
    pub fn new() -> Self {
        Wallet {
            accounts: HashMap::new(),
            keypairs: HashMap::new(),
        }
    }

    /// Create a new account
    pub fn create_account(&mut self) -> String {
        let (secret_key, public_key) = generate_keypair();
        let address = public_key_to_address(&public_key);

        let account = Account::new_with_balance(address.clone(), 0);
        self.accounts.insert(address.clone(), account);
        self.keypairs.insert(address.clone(), secret_key);

        address
    }

    /// Import account with secret key
    pub fn import_account(&mut self, secret_key_hex: &str) -> Result<String, String> {
        let secret_bytes = hex::decode(secret_key_hex)
            .map_err(|e| format!("Invalid hex: {}", e))?;

        let secret_key = SecretKey::from_slice(&secret_bytes)
            .map_err(|e| format!("Invalid key: {}", e))?;

        let address = secret_key_to_address(&secret_key);

        let account = Account::new_with_balance(address.clone(), 0);
        self.accounts.insert(address.clone(), account);
        self.keypairs.insert(address.clone(), secret_key);

        Ok(address)
    }

    /// Get account by address
    pub fn get_account(&self, address: &str) -> Option<&Account> {
        self.accounts.get(address)
    }

    /// Get mutable account
    pub fn get_account_mut(&mut self, address: &str) -> Option<&mut Account> {
        self.accounts.get_mut(address)
    }

    /// Get secret key for address
    pub fn get_secret_key(&self, address: &str) -> Option<&SecretKey> {
        self.keypairs.get(address)
    }

    /// Get all addresses
    pub fn get_addresses(&self) -> Vec<String> {
        self.accounts.keys().cloned().collect()
    }

    /// Update account balance
    pub fn update_balance(&mut self, address: &str, amount: i64) -> Result<(), String> {
        let account = self.accounts.get_mut(address)
            .ok_or("Account not found")?;

        if amount < 0 {
            let abs_amount = (-amount) as u64;
            if account.balance < abs_amount {
                return Err("Insufficient balance".to_string());
            }
            account.balance -= abs_amount;
        } else {
            account.balance += amount as u64;
        }

        Ok(())
    }

    /// Transfer between accounts
    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), String> {
        let from_account = self.accounts.get_mut(from)
            .ok_or("Sender account not found")?;

        if from_account.balance < amount {
            return Err("Insufficient balance".to_string());
        }

        from_account.balance -= amount;

        let to_account = self.accounts.get_mut(to)
            .ok_or("Recipient account not found")?;

        to_account.balance += amount;

        Ok(())
    }
}

/// Thread-safe wallet wrapper
pub type SharedWallet = Arc<RwLock<Wallet>>;

pub fn new_wallet() -> SharedWallet {
    Arc::new(RwLock::new(Wallet::new()))
}

/// Token/Token transfer message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub value: u64,
    pub fee: u64,
    pub nonce: u64,
}

impl Transfer {
    pub fn total(&self) -> u64 {
        self.value + self.fee
    }

    pub fn validate(&self) -> bool {
        !self.from.is_empty() && !self.to.is_empty() && self.value > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_create_account() {
        let mut wallet = Wallet::new();
        let address = wallet.create_account();
        assert!(!address.is_empty());

        let account = wallet.get_account(&address).unwrap();
        assert_eq!(account.balance, 0);
    }

    #[test]
    fn test_wallet_transfer() {
        let mut wallet = Wallet::new();
        let addr1 = wallet.create_account();
        let addr2 = wallet.create_account();

        // Add some balance to addr1
        wallet.update_balance(&addr1, 1000).unwrap();

        // Transfer
        wallet.transfer(&addr1, &addr2, 500).unwrap();

        assert_eq!(wallet.get_account(&addr1).unwrap().balance, 500);
        assert_eq!(wallet.get_account(&addr2).unwrap().balance, 500);
    }
}