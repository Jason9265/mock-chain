# Private Blockchain Node

Private blockchain system - Rust implementation

## Requirements

- Rust 1.70+
- Cargo (Rust package manager)

## Install Rust

If Rust is not installed, run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Or visit: https://rustup.rs/

## Quick Start

### 1. Build Project

```bash
cargo build --release
```

### 2. Start Node

```bash
cargo run --release
```

Service runs at `http://localhost:8545`.

## API Endpoints

### Basic Info

| Method | Path | Description |
|--------|------|-------------|
| GET | `/` | Root, returns API documentation |
| GET | `/node_info` | Get node information |
| GET | `/height` | Get chain height |
| GET | `/block/:number` | Get block by number |

### Account Management

| Method | Path | Description |
|--------|------|-------------|
| POST | `/account/create` | Create new account |
| GET | `/account/:address/balance` | Get account balance |
| GET | `/accounts` | Get all accounts |

### Transfer

| Method | Path | Description |
|--------|------|-------------|
| POST | `/transfer` | Transfer tokens |

Request Body:
```json
{
  "from": "sender_address",
  "to": "recipient_address",
  "amount": 100
}
```

### Block Operations

| Method | Path | Description |
|--------|------|-------------|
| GET | `/block/:number` | Get block by number |
| POST | `/mine` | Mine new block |

Request Body:
```json
{
  "miner": "miner_address"
}
```

### Data Record

Record data on blockchain with immutable hash for evidence.

| Method | Path | Description |
|--------|------|-------------|
| POST | `/record` | Create data record |
| POST | `/record/verify` | Verify data record |

#### Create Record Request:
```json
{
  "content_type": "text",
  "content": "content to record",
  "metadata": "{\"author\": \"john\"}",
  "creator": "creator_address"
}
```

#### Verify Request:
```json
{
  "tx_hash": "transaction_hash",
  "content": "original content (optional, for integrity verification)"
}
```

### Product Anti-Counterfeit

Register unique product identifiers and production info for anti-counterfeit verification.

| Method | Path | Description |
|--------|------|-------------|
| POST | `/product/register` | Register product |
| POST | `/product/verify` | Verify product authenticity |
| GET | `/products` | Get all registered products |
| POST | `/product/update` | Update product info |

#### Register Product Request:
```json
{
  "product_id": "SKU123456",
  "product_name": "Product Name",
  "price": 1000,
  "owner": "Owner Name",
  "location": "Location",
  "details": "{\"color\": \"red\"}",
  "issuer": "issuer_address"
}
```

#### Verify Product Request:
```json
{
  "product_id": "SKU123456",
  "original_data": "original data (optional)"
}
```

#### Update Product Request:
```json
{
  "product_id": "SKU123456",
  "owner": "New Owner",
  "location": "New Location",
  "price": 2000,
  "details": "{\"status\": \"sold\"}",
  "issuer": "issuer_address"
}
```

## Test Results

### Data Record Tests (All Passed ✅)

| Test Case | Description | Result |
|-----------|-------------|--------|
| Create Record | Submit text content | ✅ Returns tx_hash, content_hash |
| Verify Valid Data | Verify with correct content | ✅ valid=true, "Data intact" |
| Verify Tampered | Verify after content modified | ✅ valid=false, "Data tampered" |
| Verify Existence | Query without content | ✅ exists=true, "Record exists" |

### Product Anti-Counterfeit Tests (All Passed ✅)

| Test Case | Description | Result |
|-----------|-------------|--------|
| Register Product | Submit product info | ✅ Returns tx_hash, product_id |
| Verify Registered | Query registered product | ✅ exists=true, "Product registered" |
| Verify Unregistered | Query non-existent product | ✅ exists=false, "Product not found" |
| Get All Products | List all products | ✅ Returns product list |
| Update Product | Update product info | ✅ Returns updated_fields |

### Test Commands

```bash
# Data Record
# 1. Create record
curl -X POST http://localhost:8545/record \
  -H "Content-Type: application/json" \
  -d '{"content_type":"text","content":"contract content","creator":"address"}'

# 2. Verify data (complete)
curl -X POST http://localhost:8545/record/verify \
  -H "Content-Type: application/json" \
  -d '{"tx_hash":"tx_hash","content":"contract content"}'

# Product Anti-Counterfeit
# 1. Register product
curl -X POST http://localhost:8545/product/register \
  -H "Content-Type: application/json" \
  -d '{"product_id":"SKU001","product_name":"Product","price":1000,"owner":"Owner","location":"Location","issuer":"address"}'

# 2. Verify product
curl -X POST http://localhost:8545/product/verify \
  -H "Content-Type: application/json" \
  -d '{"product_id":"SKU001"}'

# 3. Get all products
curl http://localhost:8545/products

# 4. Update product (requires original issuer)
curl -X POST http://localhost:8545/product/update \
  -H "Content-Type: application/json" \
  -d '{"product_id":"SKU001","owner":"NewOwner","price":2000,"issuer":"address"}'
```

## Examples

### 1. Get Node Info

```bash
curl http://localhost:8545/node_info
```

Response:
```json
{
  "success": true,
  "data": {
    "version": "1.0.0",
    "chain_height": 0,
    "peer_count": 0,
    "network_id": "private-chain"
  },
  "error": null
}
```

### 2. Create Account

```bash
curl -X POST http://localhost:8545/account/create
```

Response:
```json
{
  "success": true,
  "data": {
    "address": "a1b2c3d4...",
    "balance": 0,
    "nonce": 0
  },
  "error": null
}
```

### 3. Get Balance

```bash
curl http://localhost:8545/account/address/balance
```

### 4. Transfer

```bash
curl -X POST http://localhost:8545/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "from": "sender_address",
    "to": "recipient_address",
    "amount": 100
  }'
```

### 5. Mine

```bash
curl -X POST http://localhost:8545/mine \
  -H "Content-Type: application/json" \
  -d '{"miner": "miner_address"}'
```

### 6. Get All Accounts

```bash
curl http://localhost:8545/accounts
```

### 7. Get Chain Height

```bash
curl http://localhost:8545/height
```

### 8. Get Block

```bash
curl http://localhost:8545/block/0
```

### 9. Create Data Record

```bash
curl -X POST http://localhost:8545/record \
  -H "Content-Type: application/json" \
  -d '{
    "content_type": "text",
    "content": "Important document content",
    "metadata": "{\"doc_type\": \"contract\"}",
    "creator": "20a986f701d7f09e6aa7ffe915f9c0b6e81f58a6"
  }'
```

Response:
```json
{
  "success": true,
  "data": {
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "timestamp": "2024-01-01T00:00:00Z",
    "creator": "20a986f701d7f09e6aa7ffe915f9c0b6e81f58a6"
  },
  "error": null
}
```

### 10. Verify Data Record

```bash
curl -X POST http://localhost:8545/record/verify \
  -H "Content-Type: application/json" \
  -d '{
    "tx_hash": "a1b2c3d4...",
    "content": "Important document content"
  }'
```

Response (Data Valid):
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": true,
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "timestamp": "2024-01-01T00:00:00Z",
    "message": "Record exists and content is valid"
  },
  "error": null
}
```

Response (Data Tampered):
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": false,
    "message": "Record exists but content has been modified"
  },
  "error": null
}
```

### 11. Register Product

```bash
curl -X POST http://localhost:8545/product/register \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "SKU123456",
    "product_name": "iPhone 15 Pro",
    "price": 9999,
    "owner": "Apple",
    "location": "Cupertino",
    "issuer": "20a986f701d7f09e6aa7ffe915f9c0b6e81f58a6"
  }'
```

### 12. Verify Product

```bash
curl -X POST http://localhost:8545/product/verify \
  -H "Content-Type: application/json" \
  -d '{"product_id": "SKU123456"}'
```

Response (Authentic):
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": true,
    "tx_hash": "b2c3d4e5...",
    "message": "Product is authentic"
  },
  "error": null
}
```

Response (Not Registered):
```json
{
  "success": true,
  "data": {
    "exists": false,
    "valid": false,
    "message": "Product not found"
  },
  "error": null
}
```

### 13. Get All Products

```bash
curl http://localhost:8545/products
```

### 14. Update Product

```bash
curl -X POST http://localhost:8545/product/update \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "SKU123456",
    "owner": "New Owner",
    "price": 8000,
    "issuer": "20a986f701d7f09e6aa7ffe915f9c0b6e81f58a6"
  }'
```

Response:
```json
{
  "success": true,
  "data": {
    "product_id": "SKU123456",
    "updated_fields": ["owner", "price"],
    "tx_hash": "c3d4e5f6...",
    "timestamp": "2024-01-02T00:00:00Z"
  },
  "error": null
}
```

## Run Tests

### Unit Tests

```bash
# Run all tests
cargo test

# Run specific module tests
cargo test crypto
cargo test block
cargo test chain
```

### Test Coverage

```bash
# Install tarpaulin (optional)
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --out Html
```

## Features

- ✅ Block creation and verification (Block, BlockHeader, Transaction)
- ✅ Account/Wallet management (Wallet, Account)
- ✅ Token transfer (Transfer)
- ✅ Data Record - Immutable evidence
- ✅ Product Anti-Counterfeit - Product traceability
- ✅ Product Update - Traceability tracking
- ✅ Proof of Work (PoW) - Reserved
- ✅ Smart Contract VM - Basic implementation
- ✅ P2P Network (libp2p) - Reserved

## Project Structure

```
mock-chain/
├── Cargo.toml           # Project config
├── README.md            # English documentation
├── README-zh.md         # Chinese documentation
└── src/
    ├── main.rs          # API server (port 8545)
    ├── block.rs         # Block, Transaction, Merkle tree
    ├── chain.rs         # Chain storage management
    ├── consensus.rs     # Consensus (PoA/PoW)
    ├── crypto/
    │   ├── mod.rs      # Crypto module exports
    │   └── hash.rs     # Cryptographic primitives
    ├── network/
    │   ├── mod.rs      # Network module exports
    │   └── p2p.rs      # P2P network (libp2p)
    ├── wallet/
    │   ├── mod.rs      # Wallet module exports
    │   └── account.rs  # Wallet account management
    └── contract/
        ├── mod.rs      # Contract module exports
        └── vm.rs       # Smart contract VM
```

## Core Modules

### block.rs - Block Structure
- `BlockHeader`: Block header (version, parent hash, merkle root, timestamp, difficulty, nonce, height)
- `Block`: Block (header + transactions)
- `Transaction`: Transaction (type, inputs, outputs, signature, data payload)
- `TxInput`: Transaction input
- `TxOutput`: Transaction output
- `TxType`: Transaction type (Transfer, DataRecord, AntiCounterfeit)
- `DataPayload`: Data record payload
- `ProductInfo`: Product information

### chain.rs - Chain Storage
- `Chain`: Blockchain management (store blocks, maintain height)
- `ChainError`: Chain operation errors

### consensus.rs - Consensus
- `Consensus`: Consensus engine
- `ConsensusConfig`: Consensus configuration
- `ConsensusType`: Consensus type (PoW, PoA)
- `Validator`: Validator

### crypto/hash.rs - Cryptography
- `sha256()`: SHA256 hash
- `double_sha256()`: Double SHA256
- `random_hash()`: Generate random hash
- `generate_keypair()`: Generate secp256k1 keypair
- `sign_message()`: ECDSA signature
- `verify_and_recover()`: Signature verification and public key recovery
- `public_key_to_address()`: Public key to address
- `secret_key_to_address()`: Secret key to address

### wallet/account.rs - Wallet
- `Account`: Account (address, balance, nonce)
- `Wallet`: Wallet (account collection)
- `Transfer`: Transfer structure
- `new_wallet()`: Create new wallet
- `create_account()`: Create account
- `get_account()`: Get account
- `update_balance()`: Update balance

### contract/vm.rs - Smart Contract
- `Contract`: Contract structure
- `ExecutionResult`: Execution result
- `LogEntry`: Log entry
- `VM`: Virtual machine (deploy, call)
- `new_vm()`: Create new VM

### network/p2p.rs - P2P Network
- `Network`: P2P network
- `NetworkConfig`: Network configuration
- `NetworkMessage`: Network message
- `PeerInfo`: Peer information

## Open Ports

| Port | Usage |
|------|-------|
| 8545 | JSON-RPC HTTP API |
| 30303 | P2P Network (Reserved) |

## Dependencies

- **Cryptography**: sha2, secp256k1, hex, base64, rand
- **Async Runtime**: tokio, futures
- **Networking**: libp2p (tcp, noise, yamux, gossipsub)
- **HTTP Server**: axum, tower, hyper
- **Serialization**: serde, serde_json
- **Utilities**: chrono, thiserror, once_cell, log, env_logger
