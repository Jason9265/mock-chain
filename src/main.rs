//! Private Blockchain Node
//!
//! A private blockchain implementation with P2P networking, smart contracts, and wallet support

mod block;
mod chain;
mod consensus;
mod crypto;
mod network;
mod wallet;
mod contract;

use std::sync::Arc;
use std::net::SocketAddr;
use tokio::sync::RwLock;
use axum::{
    Router,
    routing::{get, post},
    Json, Extension,
};
use serde::{Deserialize, Serialize};

use chain::{Chain, SharedChain};
use wallet::account::{Wallet, SharedWallet, new_wallet};
use contract::vm::{VM, SharedVM, new_vm};
use consensus::{Consensus, ConsensusConfig, ConsensusType};
use block::{Block, Transaction, TxOutput, TxInput};
use network::p2p::Network;

// ============ API Types ============

#[derive(Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T> ApiResponse<T> {
    fn success(data: T) -> Self {
        ApiResponse {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn error(msg: &str) -> Self {
        ApiResponse {
            success: false,
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

#[derive(Deserialize)]
struct CreateAccountRequest {}

#[derive(Deserialize)]
struct TransferRequest {
    from: String,
    to: String,
    amount: u64,
}

#[derive(Deserialize)]
struct MineBlockRequest {
    miner: String,
}

// ============ Data Record Types (数据存证) ============

#[derive(Deserialize)]
struct DataRecordRequest {
    /// Content type: text, json, image
    content_type: String,
    /// The data content to record
    content: String,
    /// Optional metadata (JSON string)
    metadata: Option<String>,
    /// Creator address
    creator: String,
}

#[derive(Serialize)]
struct DataRecordInfo {
    /// Transaction hash (唯一存证ID)
    tx_hash: String,
    /// Content hash (数据指纹)
    content_hash: String,
    /// Timestamp
    timestamp: String,
    /// Creator address
    creator: String,
}

#[derive(Deserialize)]
struct VerifyRecordRequest {
    /// Transaction hash to verify
    tx_hash: String,
    /// Optional: content to verify integrity
    content: Option<String>,
}

#[derive(Serialize)]
struct VerifyResult {
    exists: bool,
    valid: bool,
    tx_hash: String,
    content_hash: String,
    timestamp: Option<String>,
    message: String,
}

// ============ Anti-Counterfeit Types (商品防伪/溯源) ============

#[derive(Deserialize)]
struct AntiCounterfeitRequest {
    /// Product unique identifier
    product_id: String,
    /// Product name
    product_name: String,
    /// Product price
    price: u64,
    /// Product owner
    owner: String,
    /// Product location
    location: String,
    /// Additional details (JSON string)
    details: Option<String>,
    /// Issuer address (who registers this product)
    issuer: String,
}

#[derive(Serialize)]
struct ProductInfoResponse {
    /// Product ID
    product_id: String,
    /// Product name
    product_name: String,
    /// Product price
    price: u64,
    /// Product owner
    owner: String,
    /// Product location
    location: String,
    /// Details
    details: Option<String>,
    /// Registration timestamp
    registered_at: String,
    /// Transaction hash
    tx_hash: String,
    /// Content hash
    content_hash: String,
    /// Issuer address
    issuer: String,
}

#[derive(Deserialize)]
struct VerifyProductRequest {
    /// Product ID to verify
    product_id: String,
    /// Optional: provide original data to verify
    original_data: Option<String>,
}

#[derive(Deserialize)]
struct UpdateProductRequest {
    /// Product ID to update
    product_id: String,
    /// New owner (optional)
    owner: Option<String>,
    /// New location (optional)
    location: Option<String>,
    /// New price (optional)
    price: Option<u64>,
    /// New details (optional)
    details: Option<String>,
    /// Issuer address (who updates this product)
    issuer: String,
}

#[derive(Serialize)]
struct UpdateProductResponse {
    /// Product ID
    product_id: String,
    /// Updated fields
    updated_fields: Vec<String>,
    /// Transaction hash
    tx_hash: String,
    /// Timestamp
    timestamp: String,
}

#[derive(Serialize)]
struct BlockInfo {
    number: u64,
    hash: String,
    parent_hash: String,
    timestamp: String,
    transactions: usize,
    miner: String,
}

#[derive(Serialize)]
struct AccountInfo {
    address: String,
    balance: u64,
    nonce: u64,
}

#[derive(Serialize)]
struct NodeInfo {
    version: String,
    chain_height: u64,
    peer_count: usize,
    network_id: String,
}

// ============ Application State ============

#[derive(Clone)]
struct AppState {
    chain: SharedChain,
    wallet: SharedWallet,
    vm: SharedVM,
    consensus: Arc<RwLock<Consensus>>,
}

// ============ API Handlers ============

/// Get node information
async fn get_node_info(
    Extension(state): Extension<AppState>,
) -> Json<ApiResponse<NodeInfo>> {
    let chain = state.chain.read().unwrap();
    let info = NodeInfo {
        version: "1.0.0".to_string(),
        chain_height: chain.height(),
        peer_count: 0,
        network_id: "private-chain".to_string(),
    };
    Json(ApiResponse::success(info))
}

/// Get block by number
async fn get_block(
    Extension(state): Extension<AppState>,
    axum::extract::Path(number): axum::extract::Path<u64>,
) -> Json<ApiResponse<BlockInfo>> {
    let chain = state.chain.read().unwrap();
    match chain.get_block_by_number(number) {
        Some(block) => {
            let info = BlockInfo {
                number: block.header.block_number,
                hash: hex::encode(block.hash()),
                parent_hash: hex::encode(block.header.previous_block_hash),
                timestamp: block.header.timestamp.to_rfc3339(),
                transactions: block.transactions.len(),
                miner: "miner".to_string(), // Simplified
            };
            Json(ApiResponse::success(info))
        }
        None => Json(ApiResponse::error("Block not found")),
    }
}

/// Get current chain height
async fn get_height(
    Extension(state): Extension<AppState>,
) -> Json<ApiResponse<u64>> {
    let chain = state.chain.read().unwrap();
    Json(ApiResponse::success(chain.height()))
}

/// Create a new account
async fn create_account(
    Extension(state): Extension<AppState>,
) -> Json<ApiResponse<AccountInfo>> {
    let address = {
        let mut wallet = state.wallet.write().unwrap();
        wallet.create_account()
    };

    let wallet = state.wallet.read().unwrap();
    let account = wallet.get_account(&address).unwrap();
    let info = AccountInfo {
        address: account.address.clone(),
        balance: account.balance,
        nonce: account.nonce,
    };
    Json(ApiResponse::success(info))
}

/// Get account balance
async fn get_balance(
    Extension(state): Extension<AppState>,
    axum::extract::Path(address): axum::extract::Path<String>,
) -> Json<ApiResponse<u64>> {
    let wallet = state.wallet.read().unwrap();
    match wallet.get_account(&address) {
        Some(account) => Json(ApiResponse::success(account.balance)),
        None => Json(ApiResponse::error("Account not found")),
    }
}

/// Transfer tokens
async fn transfer(
    Extension(state): Extension<AppState>,
    Json(req): Json<TransferRequest>,
) -> Json<ApiResponse<String>> {
    let mut wallet = state.wallet.write().unwrap();
    match wallet.transfer(&req.from, &req.to, req.amount) {
        Ok(_) => Json(ApiResponse::success("Transfer successful".to_string())),
        Err(e) => Json(ApiResponse::error(&e)),
    }
}

/// Mine a new block
async fn mine_block(
    Extension(state): Extension<AppState>,
    Json(req): Json<MineBlockRequest>,
) -> Json<ApiResponse<BlockInfo>> {
    let (prev_hash, block_number) = {
        let chain = state.chain.read().unwrap();
        let best = chain.get_best_block().unwrap();
        (best.hash(), best.header.block_number + 1)
    };

    // Create coinbase transaction
    let coinbase = Transaction::new(
        vec![],
        vec![TxOutput::new(req.miner.clone(), 10)],
        0,
    );

    // Create and add block
    let block = Block::new(vec![coinbase], prev_hash, block_number);

    let mut chain = state.chain.write().unwrap();
    match chain.add_block(block) {
        Ok(hash) => {
            let block = chain.get_block(&hash).unwrap();
            let info = BlockInfo {
                number: block.header.block_number,
                hash: hex::encode(hash),
                parent_hash: hex::encode(block.header.previous_block_hash),
                timestamp: block.header.timestamp.to_rfc3339(),
                transactions: block.transactions.len(),
                miner: req.miner,
            };
            Json(ApiResponse::success(info))
        }
        Err(e) => Json(ApiResponse::error(&format!("{:?}", e))),
    }
}

/// Get all accounts
async fn get_accounts(
    Extension(state): Extension<AppState>,
) -> Json<ApiResponse<Vec<AccountInfo>>> {
    let wallet = state.wallet.read().unwrap();
    let accounts: Vec<AccountInfo> = wallet.get_addresses()
        .iter()
        .map(|addr| {
            let acc = wallet.get_account(addr).unwrap();
            AccountInfo {
                address: acc.address.clone(),
                balance: acc.balance,
                nonce: acc.nonce,
            }
        })
        .collect();
    Json(ApiResponse::success(accounts))
}

// ============ Data Record API (数据存证) ============

/// Create a new data record (数据存证)
async fn create_data_record(
    Extension(state): Extension<AppState>,
    Json(req): Json<DataRecordRequest>,
) -> Json<ApiResponse<DataRecordInfo>> {
    use crate::block::{DataPayload, Transaction};
    use chrono::Utc;
    use crate::crypto::hash::sha256;

    // Compute content hash (数据指纹)
    let content_hash = hex::encode(sha256(req.content.as_bytes()));

    // Create data payload
    let payload = DataPayload {
        content_type: req.content_type,
        content: req.content.clone(),
        metadata: req.metadata,
        timestamp: Utc::now(),
        creator: req.creator.clone(),
        previous_record_hash: None,
        product_info: None,
    };

    // Create transaction
    let tx = Transaction::new_data_record(payload);

    // Get previous block hash
    let (prev_hash, block_number) = {
        let chain = state.chain.read().unwrap();
        let best = chain.get_best_block().unwrap();
        (best.hash(), best.header.block_number + 1)
    };

    // Create and add block with the record
    let block = Block::new(vec![tx.clone()], prev_hash, block_number);
    {
        let mut chain = state.chain.write().unwrap();
        if let Err(e) = chain.add_block(block) {
            return Json(ApiResponse::error(&format!("Failed to save record: {:?}", e)));
        }
    }

    let info = DataRecordInfo {
        tx_hash: hex::encode(tx.id),
        content_hash,
        timestamp: Utc::now().to_rfc3339(),
        creator: req.creator,
    };
    Json(ApiResponse::success(info))
}

/// Verify a data record (验证数据存证)
async fn verify_data_record(
    Extension(state): Extension<AppState>,
    Json(req): Json<VerifyRecordRequest>,
) -> Json<ApiResponse<VerifyResult>> {
    use crate::crypto::hash::sha256;

    // Parse tx hash
    let tx_hash_bytes = match hex::decode(&req.tx_hash) {
        Ok(bytes) if bytes.len() == 32 => {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&bytes);
            arr
        }
        _ => {
            return Json(ApiResponse::success(VerifyResult {
                exists: false,
                valid: false,
                tx_hash: req.tx_hash,
                content_hash: String::new(),
                timestamp: None,
                message: "Invalid transaction hash format".to_string(),
            }));
        }
    };

    // Search for transaction in chain
    let chain = state.chain.read().unwrap();
    let mut found_tx = None;
    let mut found_timestamp = None;

    let height = chain.height();
    for i in 0..=height {
        if let Some(block) = chain.get_block_by_number(i) {
            for tx in &block.transactions {
                if tx.id == tx_hash_bytes {
                    found_tx = Some(tx.clone());
                    found_timestamp = Some(block.header.timestamp);
                    break;
                }
            }
            if found_tx.is_some() {
                break;
            }
        }
    }

    match (found_tx, req.content) {
        (Some(tx), Some(content)) => {
            // Verify content integrity
            let computed_hash = sha256(content.as_bytes());
            let computed_hash_hex = hex::encode(computed_hash);

            let data = tx.data.as_ref();
            let stored_hash = data.map(|d| hex::encode(sha256(d.content.as_bytes()))).unwrap_or_default();

            let valid = stored_hash == computed_hash_hex;

            Json(ApiResponse::success(VerifyResult {
                exists: true,
                valid,
                tx_hash: req.tx_hash,
                content_hash: stored_hash,
                timestamp: found_timestamp.map(|t| t.to_rfc3339()),
                message: if valid {
                    "Record exists and content is valid (数据完整未被篡改)".to_string()
                } else {
                    "Record exists but content has been modified (数据已被篡改)".to_string()
                },
            }))
        }
        (Some(tx), None) => {
            // Only verify existence
            let data = tx.data.as_ref();
            let stored_hash = data.map(|d| hex::encode(sha256(d.content.as_bytes()))).unwrap_or_default();

            Json(ApiResponse::success(VerifyResult {
                exists: true,
                valid: true,
                tx_hash: req.tx_hash,
                content_hash: stored_hash,
                timestamp: found_timestamp.map(|t| t.to_rfc3339()),
                message: "Record exists (记录存在)".to_string(),
            }))
        }
        (None, _) => Json(ApiResponse::success(VerifyResult {
            exists: false,
            valid: false,
            tx_hash: req.tx_hash,
            content_hash: String::new(),
            timestamp: None,
            message: "Record not found (记录不存在)".to_string(),
        })),
    }
}

// ============ Anti-Counterfeit API (商品防伪/溯源) ============

/// Register a product (商品防伪/溯源登记)
async fn register_product(
    Extension(state): Extension<AppState>,
    Json(req): Json<AntiCounterfeitRequest>,
) -> Json<ApiResponse<ProductInfoResponse>> {
    use crate::block::{DataPayload, ProductInfo, Transaction};
    use chrono::Utc;
    use crate::crypto::hash::sha256;

    // Compute content hash
    let content = format!(
        "{}{}{}{}{}",
        req.product_id, req.product_name, req.price, req.owner, req.location
    );
    let content_hash = hex::encode(sha256(content.as_bytes()));

    // Create product info
    let product_info = ProductInfo {
        product_id: req.product_id.clone(),
        product_name: req.product_name.clone(),
        price: req.price,
        owner: req.owner.clone(),
        location: req.location.clone(),
        issuer: req.issuer.clone(),
        details: req.details.clone(),
    };

    // Create data payload
    let payload = DataPayload {
        content_type: "product".to_string(),
        content: content.clone(),
        metadata: None,
        timestamp: Utc::now(),
        creator: req.issuer.clone(),
        previous_record_hash: None,
        product_info: Some(product_info),
    };

    // Create transaction
    let tx = Transaction::new_anti_counterfeit(payload);

    // Create and add block
    let (prev_hash, block_number) = {
        let chain = state.chain.read().unwrap();
        let best = chain.get_best_block().unwrap();
        (best.hash(), best.header.block_number + 1)
    };

    let block = Block::new(vec![tx.clone()], prev_hash, block_number);
    {
        let mut chain = state.chain.write().unwrap();
        if let Err(e) = chain.add_block(block) {
            return Json(ApiResponse::error(&format!("Failed to register product: {:?}", e)));
        }
    }

    let info = ProductInfoResponse {
        product_id: req.product_id,
        product_name: req.product_name,
        price: req.price,
        owner: req.owner,
        location: req.location,
        details: req.details,
        registered_at: Utc::now().to_rfc3339(),
        tx_hash: hex::encode(tx.id),
        content_hash,
        issuer: req.issuer,
    };
    Json(ApiResponse::success(info))
}

/// Verify a product (验证商品防伪/溯源)
async fn verify_product(
    Extension(state): Extension<AppState>,
    Json(req): Json<VerifyProductRequest>,
) -> Json<ApiResponse<VerifyResult>> {
    use crate::crypto::hash::sha256;

    // Search for product in chain
    let chain = state.chain.read().unwrap();
    let mut found_tx = None;
    let mut found_timestamp = None;
    let mut found_product_info = None;

    let height = chain.height();
    for i in 0..=height {
        if let Some(block) = chain.get_block_by_number(i) {
            for tx in &block.transactions {
                if tx.tx_type == crate::block::TxType::AntiCounterfeit {
                    if let Some(data) = &tx.data {
                        if let Some(info) = &data.product_info {
                            if info.product_id == req.product_id {
                                found_tx = Some(tx.clone());
                                found_timestamp = Some(block.header.timestamp);
                                found_product_info = Some(info.clone());
                                break;
                            }
                        }
                    }
                }
            }
            if found_tx.is_some() {
                break;
            }
        }
    }

    match (found_tx, found_product_info, req.original_data) {
        (Some(tx), Some(product_info), Some(original_data)) => {
            // Verify with original data
            let content = format!(
                "{}{}{}{}{}",
                product_info.product_id,
                product_info.product_name,
                product_info.price,
                product_info.owner,
                product_info.location
            );
            let computed_hash = sha256(content.as_bytes());
            let stored_content_hash = sha256(original_data.as_bytes());

            let valid = computed_hash == stored_content_hash;

            Json(ApiResponse::success(VerifyResult {
                exists: true,
                valid,
                tx_hash: hex::encode(tx.id),
                content_hash: hex::encode(stored_content_hash),
                timestamp: found_timestamp.map(|t| t.to_rfc3339()),
                message: if valid {
                    "Product is authentic (商品为正品)".to_string()
                } else {
                    "Product verification failed (商品验证失败)".to_string()
                },
            }))
        }
        (Some(tx), Some(product_info), None) => {
            // Only verify existence
            Json(ApiResponse::success(VerifyResult {
                exists: true,
                valid: true,
                tx_hash: hex::encode(tx.id),
                content_hash: hex::encode(sha256(
                    format!(
                        "{}{}{}{}{}",
                        product_info.product_id,
                        product_info.product_name,
                        product_info.price,
                        product_info.owner,
                        product_info.location
                    ).as_bytes()
                )),
                timestamp: found_timestamp.map(|t| t.to_rfc3339()),
                message: "Product registered (商品已登记)".to_string(),
            }))
        }
        // This case shouldn't happen since we check product_info in the search loop
        (Some(_), None, _) | (None, Some(_), _) => Json(ApiResponse::success(VerifyResult {
            exists: false,
            valid: false,
            tx_hash: String::new(),
            content_hash: String::new(),
            timestamp: None,
            message: "Product data inconsistent (商品数据不一致)".to_string(),
        })),
        (None, _, _) => Json(ApiResponse::success(VerifyResult {
            exists: false,
            valid: false,
            tx_hash: String::new(),
            content_hash: String::new(),
            timestamp: None,
            message: "Product not found (商品未登记)".to_string(),
        })),
    }
}

/// Get all registered products
async fn get_products(
    Extension(state): Extension<AppState>,
) -> Json<ApiResponse<Vec<ProductInfoResponse>>> {
    use crate::block::TxType;

    let chain = state.chain.read().unwrap();
    let mut products = Vec::new();

    let height = chain.height();
    for i in 0..=height {
        if let Some(block) = chain.get_block_by_number(i) {
            for tx in &block.transactions {
                if tx.tx_type == TxType::AntiCounterfeit {
                    if let Some(data) = &tx.data {
                        if let Some(info) = &data.product_info {
                            products.push(ProductInfoResponse {
                                product_id: info.product_id.clone(),
                                product_name: info.product_name.clone(),
                                price: info.price,
                                owner: info.owner.clone(),
                                location: info.location.clone(),
                                details: info.details.clone(),
                                registered_at: block.header.timestamp.to_rfc3339(),
                                tx_hash: hex::encode(tx.id),
                                content_hash: hex::encode(crate::crypto::hash::sha256(
                                    format!(
                                        "{}{}{}{}{}",
                                        info.product_id, info.product_name,
                                        info.price, info.owner, info.location
                                    ).as_bytes()
                                )),
                                issuer: data.creator.clone(),
                            });
                        }
                    }
                }
            }
        }
    }

    Json(ApiResponse::success(products))
}

/// Update product information (更新商品信息)
async fn update_product(
    Extension(state): Extension<AppState>,
    Json(req): Json<UpdateProductRequest>,
) -> Json<ApiResponse<UpdateProductResponse>> {
    use crate::block::{DataPayload, ProductInfo, Transaction};
    use chrono::Utc;
    use crate::crypto::hash::sha256;

    // Find existing product
    let chain = state.chain.read().unwrap();
    let mut found_tx = None;
    let mut found_product_info = None;
    let mut found_timestamp = None;

    let height = chain.height();
    for i in 0..=height {
        if let Some(block) = chain.get_block_by_number(i) {
            for tx in &block.transactions {
                if tx.tx_type == crate::block::TxType::AntiCounterfeit {
                    if let Some(data) = &tx.data {
                        if let Some(info) = &data.product_info {
                            if info.product_id == req.product_id {
                                found_tx = Some(tx.clone());
                                found_product_info = Some(info.clone());
                                found_timestamp = Some(block.header.timestamp);
                                break;
                            }
                        }
                    }
                }
            }
            if found_tx.is_some() {
                break;
            }
        }
    }
    drop(chain);

    // Check if product exists
    let old_info = match found_product_info {
        Some(info) => info,
        None => {
            return Json(ApiResponse::error("Product not found (商品不存在)"));
        }
    };

    // Check if issuer matches (only original issuer can update)
    if old_info.issuer != req.issuer {
        return Json(ApiResponse::error("Unauthorized: only issuer can update product (无权限)"));
    }

    // Save old values for comparison
    let old_owner = old_info.owner.clone();
    let old_location = old_info.location.clone();
    let old_price = old_info.price;

    // Build updated product info
    let new_owner = req.owner.clone().unwrap_or(old_owner.clone());
    let new_location = req.location.clone().unwrap_or(old_location.clone());
    let new_price = req.price.unwrap_or(old_price);
    let new_details = req.details.clone().or(old_info.details.clone());

    // Track updated fields
    let mut updated_fields = Vec::new();
    if req.owner.is_some() && req.owner.as_ref().unwrap() != &old_owner {
        updated_fields.push("owner".to_string());
    }
    if req.location.is_some() && req.location.as_ref().unwrap() != &old_location {
        updated_fields.push("location".to_string());
    }
    if req.price.is_some() && req.price != Some(old_price) {
        updated_fields.push("price".to_string());
    }
    if req.details.is_some() {
        updated_fields.push("details".to_string());
    }

    if updated_fields.is_empty() {
        return Json(ApiResponse::error("No fields to update (没有需要更新的字段)"));
    }

    // Create updated product info
    let product_info = ProductInfo {
        product_id: req.product_id.clone(),
        product_name: old_info.product_name.clone(),
        price: new_price,
        owner: new_owner,
        location: new_location,
        issuer: req.issuer.clone(),
        details: new_details,
    };

    // Compute new content hash
    let content = format!(
        "{}{}{}{}{}",
        product_info.product_id,
        product_info.product_name,
        product_info.price,
        product_info.owner,
        product_info.location
    );
    let _content_hash = hex::encode(sha256(content.as_bytes()));

    // Create data payload with update marker
    let payload = DataPayload {
        content_type: "product_update".to_string(),
        content: content.clone(),
        metadata: None,
        timestamp: Utc::now(),
        creator: req.issuer.clone(),
        previous_record_hash: Some(hex::encode(found_tx.unwrap().id)),
        product_info: Some(product_info),
    };

    // Create transaction
    let tx = Transaction::new_anti_counterfeit(payload);

    // Create and add block
    let (prev_hash, block_number) = {
        let chain = state.chain.read().unwrap();
        let best = chain.get_best_block().unwrap();
        (best.hash(), best.header.block_number + 1)
    };

    let block = Block::new(vec![tx.clone()], prev_hash, block_number);
    {
        let mut chain = state.chain.write().unwrap();
        if let Err(e) = chain.add_block(block) {
            return Json(ApiResponse::error(&format!("Failed to update product: {:?}", e)));
        }
    }

    let response = UpdateProductResponse {
        product_id: req.product_id,
        updated_fields,
        tx_hash: hex::encode(tx.id),
        timestamp: Utc::now().to_rfc3339(),
    };
    Json(ApiResponse::success(response))
}

// ============ Main ============

#[tokio::main]
async fn main() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    log::info!("Starting Private Blockchain Node...");

    // Initialize components
    let chain = chain::new_chain();
    let wallet = new_wallet();
    let vm = new_vm();

    // Create genesis account with some balance
    {
        let mut wallet = wallet.write().unwrap();
        let addr = wallet.create_account();
        wallet.update_balance(&addr, 10000).unwrap();
    }

    // Initialize consensus
    let config = ConsensusConfig {
        consensus_type: ConsensusType::ProofOfAuthority,
        difficulty: 4,
        validators: vec![],
        block_time_ms: 3000,
        max_block_size: 1024 * 1024,
    };
    let consensus = Arc::new(RwLock::new(Consensus::new(config)));

    // Create app state
    let state = AppState {
        chain: chain.clone(),
        wallet: wallet.clone(),
        vm: vm.clone(),
        consensus,
    };

    // Build router
    let app = Router::new()
        .route("/", get(root))
        .route("/node_info", get(get_node_info))
        .route("/block/:number", get(get_block))
        .route("/height", get(get_height))
        .route("/accounts", get(get_accounts))
        .route("/account/create", post(create_account))
        .route("/account/:address/balance", get(get_balance))
        .route("/transfer", post(transfer))
        .route("/mine", post(mine_block))
        // Data Record API (数据存证)
        .route("/record", post(create_data_record))
        .route("/record/verify", post(verify_data_record))
        // Anti-Counterfeit API (商品防伪)
        .route("/product/register", post(register_product))
        .route("/product/verify", post(verify_product))
        .route("/product/update", post(update_product))
        .route("/products", get(get_products))
        .layer(Extension(state));

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8545));
    log::info!("Blockchain node listening on http://{}", addr);
    log::info!("API available at:");
    log::info!("  - GET  /node_info      - Node information");
    log::info!("  - GET  /block/:number  - Get block by number");
    log::info!("  - GET  /height         - Get chain height");
    log::info!("  - GET  /accounts       - List all accounts");
    log::info!("  - POST /account/create - Create new account");
    log::info!("  - GET  /account/:addr/balance - Get account balance");
    log::info!("  - POST /transfer       - Transfer tokens");
    log::info!("  - POST /mine          - Mine a new block");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    r#"
    ╔══════════════════════════════════════════════════════════════════╗
    ║              Mock Chain Blockchain Node API                      ║
    ║                     商品防伪 / 溯源系统                          ║
    ╚══════════════════════════════════════════════════════════════════╝

    [基础接口]
    - GET  /node_info                    - 节点信息
    - GET  /block/:number                 - 获取区块
    - GET  /height                        - 链高度
    - GET  /accounts                      - 所有账户
    - POST /account/create                - 创建账户
    - GET  /account/:address/balance      - 账户余额
    - POST /transfer                      - 转账
    - POST /mine                          - 挖矿

    [商品防伪/溯源 API]
    - POST /product/register              - 注册商品
    - POST /product/verify               - 验证商品
    - POST /product/update               - 更新商品
    - GET  /products                     - 所有商品

    [数据存证 API]
    - POST /record                        - 创建存证
    - POST /record/verify                 - 验证存证

    ════════════════════════════════════════════════════════════════════
    商品溯源示例：
    1. 创建账户: POST /account/create
    2. 注册商品: POST /product/register
       {"product_id":"prod001","product_name":"花瓶","price":1000,
        "owner":"Jason","location":"福州","issuer":"地址"}
    3. 验证商品: POST /product/verify {"product_id":"prod001"}
    4. 更新商品: POST /product/update
       {"product_id":"prod001","owner":"李四","price":2000,"issuer":"地址"}
    5. 查询历史: GET /products
    ════════════════════════════════════════════════════════════════════
    "#
}