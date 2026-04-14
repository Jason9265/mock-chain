# Private Blockchain Node

私有链区块链系统 - Rust 实现

## 环境要求

- Rust 1.70+
- Cargo (Rust 包管理器)

## 安装 Rust

如果还没有安装 Rust，运行以下命令：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

或参考: https://rustup.rs/

## 快速开始

### 1. 编译项目

```bash
cargo build --release
```

### 2. 启动节点

```bash
cargo run --release
```

服务将在 `http://localhost:8545` 启动。

## API 接口

### 基础信息

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/` | 根路径，返回 API 文档 |
| GET | `/node_info` | 获取节点信息 |
| GET | `/height` | 获取链高度 |
| GET | `/block/:number` | 获取指定区块 |

### 账户管理

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/account/create` | 创建新账户 |
| GET | `/account/:address/balance` | 查询账户余额 |
| GET | `/accounts` | 获取所有账户 |

### 交易转账

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/transfer` | 转账 |

请求体:
```json
{
  "from": "账户地址",
  "to": "目标地址",
  "amount": 100
}
```

### 区块操作

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/block/:number` | 获取指定区块 |
| POST | `/mine` | 挖矿产生新区块 |

请求体:
```json
{
  "miner": "挖矿者地址"
}
```

### 数据存证 (Data Record)

利用区块链不可篡改性记录数据，生成数据指纹存证。

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/record` | 创建数据存证 |
| POST | `/record/verify` | 验证数据存证 |

#### 创建存证请求体:
```json
{
  "content_type": "text",
  "content": "要存证的内容",
  "metadata": "{\"author\": \"john\"}",
  "creator": "创建者地址"
}
```

#### 验证请求体:
```json
{
  "tx_hash": "存证交易哈希",
  "content": "原始内容(可选，用于验证完整性)"
}
```

### 商品防伪 (Anti-Counterfeit)

为商品生成唯一标识，记录生产信息，实现防伪验证。

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/product/register` | 注册商品 |
| POST | `/product/verify` | 验证商品真伪 |
| GET | `/products` | 获取所有已注册商品 |

#### 注册商品请求体:
```json
{
  "product_id": "SKU123456",
  "product_name": "商品名称",
  "manufacture_date": "2024-01-01",
  "batch_number": "Batch001",
  "manufacturer": "生产厂家",
  "details": "{\"color\": \"red\"}",
  "issuer": "发行者地址"
}
```

#### 验证商品请求体:
```json
{
  "product_id": "SKU123456",
  "original_data": "原始数据(可选)"
}
```

### 更新商品

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/product/update` | 更新商品信息 |

#### 更新商品请求体:
```json
{
  "product_id": "SKU123456",
  "owner": "新所有者",
  "location": "新位置",
  "price": 2000,
  "details": "{\"status\": \"已售出\"}",
  "issuer": "发行者地址"
}
```

## 功能测试结果

### 数据存证测试 (全部通过 ✅)

| 测试场景 | 说明 | 结果 |
|---------|------|------|
| 创建存证 | 提交文本内容存证 | ✅ 成功返回 tx_hash, content_hash |
| 验证完整数据 | 使用正确内容验证 | ✅ valid=true, "数据完整未被篡改" |
| 验证篡改数据 | 内容被修改后验证 | ✅ valid=false, "数据已被篡改" |
| 只验证存在性 | 不提供内容仅查询 | ✅ exists=true, "记录存在" |

### 商品防伪测试 (全部通过 ✅)

| 测试场景 | 说明 | 结果 |
|---------|------|------|
| 注册商品 | 提交商品信息 | ✅ 成功返回 tx_hash, product_id |
| 验证已注册商品 | 查询已注册商品 | ✅ exists=true, "商品已登记" |
| 验证未注册商品 | 查询不存在商品 | ✅ exists=false, "商品未登记" |
| 获取所有商品 | 列出所有已注册商品 | ✅ 返回商品列表 |
| 更新商品 | 更新商品信息 | ✅ 成功返回 updated_fields |

### 测试命令示例

```bash
# 数据存证
# 1. 创建存证
curl -X POST http://localhost:8545/record \
  -H "Content-Type: application/json" \
  -d '{"content_type":"text","content":"合同内容","creator":"地址"}'

# 2. 验证数据 (完整)
curl -X POST http://localhost:8545/record/verify \
  -H "Content-Type: application/json" \
  -d '{"tx_hash":"交易哈希","content":"合同内容"}'

# 商品防伪
# 1. 注册商品
curl -X POST http://localhost:8545/product/register \
  -H "Content-Type: application/json" \
  -d '{"product_id":"SKU001","product_name":"商品","manufacturer":"厂家","issuer":"地址","price":1000,"owner":"所有者","location":"地址"}'

# 2. 验证商品
curl -X POST http://localhost:8545/product/verify \
  -H "Content-Type: application/json" \
  -d '{"product_id":"SKU001"}'

# 3. 获取所有商品
curl http://localhost:8545/products

# 4. 更新商品 (需要原发行者)
curl -X POST http://localhost:8545/product/update \
  -H "Content-Type: application/json" \
  -d '{"product_id":"SKU001","owner":"新所有者","price":2000,"issuer":"地址"}'
```

## 测试示例

### 1. 查看节点信息

```bash
curl http://localhost:8545/node_info
```

响应:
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

### 2. 创建账户

```bash
curl -X POST http://localhost:8545/account/create
```

响应:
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

### 3. 查询余额

```bash
curl http://localhost:8545/account/账户地址/balance
```

### 4. 转账

```bash
curl -X POST http://localhost:8545/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "from": "发送者地址",
    "to": "接收者地址",
    "amount": 100
  }'
```

### 5. 挖矿

```bash
curl -X POST http://localhost:8545/mine \
  -H "Content-Type: application/json" \
  -d '{"miner": "miner_address"}'
```

### 6. 获取所有账户

```bash
curl http://localhost:8545/accounts
```

### 7. 获取链高度

```bash
curl http://localhost:8545/height
```

### 8. 获取指定区块

```bash
curl http://localhost:8545/block/0
```

### 9. 创建数据存证

```bash
curl -X POST http://localhost:8545/record \
  -H "Content-Type: application/json" \
  -d '{
    "content_type": "text",
    "content": "重要文件内容摘要",
    "metadata": "{\"doc_type\": \"contract\"}",
    "creator": "20a986f701d7f09e6aa7ffe915f9c0b6e81f58a6"
  }'
```

响应:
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

### 10. 验证数据存证

```bash
curl -X POST http://localhost:8545/record/verify \
  -H "Content-Type: application/json" \
  -d '{
    "tx_hash": "a1b2c3d4...",
    "content": "重要文件内容摘要"
  }'
```

响应 (数据完整):
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": true,
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "timestamp": "2024-01-01T00:00:00Z",
    "message": "Record exists and content is valid (数据完整未被篡改)"
  },
  "error": null
}
```

响应 (数据被篡改):
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": false,
    "message": "Record exists but content has been modified (数据已被篡改)"
  },
  "error": null
}
```

### 11. 注册商品防伪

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

### 12. 验证商品真伪

```bash
curl -X POST http://localhost:8545/product/verify \
  -H "Content-Type: application/json" \
  -d '{"product_id": "SKU123456"}'
```

响应 (正品):
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": true,
    "tx_hash": "b2c3d4e5...",
    "message": "Product is authentic (商品为正品)"
  },
  "error": null
}
```

响应 (未注册):
```json
{
  "success": true,
  "data": {
    "exists": false,
    "valid": false,
    "message": "Product not found (商品未登记)"
  },
  "error": null
}
```

### 13. 获取所有已注册商品

```bash
curl http://localhost:8545/products
```

### 14. 更新商品信息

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

响应:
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

## 运行测试

### 单元测试

```bash
# 运行所有测试
cargo test

# 运行特定模块测试
cargo test crypto
cargo test block
cargo test chain
```

### 测试覆盖

```bash
# 安装 tarpaulin (可选)
cargo install cargo-tarpaulin

# 生成覆盖率报告
cargo tarpaulin --out Html
```

## 功能特性

- ✅ 区块创建与验证 (Block, BlockHeader, Transaction)
- ✅ 账户/钱包管理 (Wallet, Account)
- ✅ 代币转账 (Transfer)
- ✅ 数据存证 (Data Record) - 不可篡改记录
- ✅ 商品防伪 (Anti-Counterfeit) - 产品追溯
- ✅ 商品更新 (Product Update) - 溯源追踪
- ✅ 简单工作量证明 (PoW) - 预留
- ✅ 智能合约虚拟机 (VM) - 基础实现
- ✅ P2P 网络模块 (libp2p) - 预留

## 项目结构

```
mock-chain/
├── Cargo.toml           # 项目配置
├── README.md            # 英文使用文档
├── README-zh.md         # 中文使用文档
└── src/
    ├── main.rs          # API 服务器入口 (端口 8545)
    ├── block.rs         # 区块、交易、Merkle树结构
    ├── chain.rs         # 链式存储管理
    ├── consensus.rs     # 共识机制 (PoA/PoW)
    ├── crypto/
    │   ├── mod.rs      # 密码学模块导出
    │   └── hash.rs     # 密码学原语 (SHA256, secp256k1)
    ├── network/
    │   ├── mod.rs      # 网络模块导出
    │   └── p2p.rs      # P2P 网络模块 (libp2p)
    ├── wallet/
    │   ├── mod.rs      # 钱包模块导出
    │   └── account.rs  # 钱包账户管理
    └── contract/
        ├── mod.rs      # 合约模块导出
        └── vm.rs       # 智能合约虚拟机
```

## 核心模块说明

### block.rs - 区块结构
- `BlockHeader`: 区块头 (版本, 父哈希, Merkle根, 时间戳, 难度目标, nonce, 区块高度)
- `Block`: 区块 (区块头 + 交易列表)
- `Transaction`: 交易 (类型, 输入, 输出, 签名, 存证数据)
- `TxInput`: 交易输入
- `TxOutput`: 交易输出
- `TxType`: 交易类型 (Transfer, DataRecord, AntiCounterfeit)
- `DataPayload`: 数据存证载荷
- `ProductInfo`: 商品信息

### chain.rs - 链式存储
- `Chain`: 区块链管理 (存储区块, 维护链高度)
- `ChainError`: 链操作错误

### consensus.rs - 共识机制
- `Consensus`: 共识引擎
- `ConsensusConfig`: 共识配置
- `ConsensusType`: 共识类型 (PoW, PoA)
- `Validator`: 验证者

### crypto/hash.rs - 密码学
- `sha256()`: SHA256 哈希
- `double_sha256()`: 双重 SHA256
- `random_hash()`: 生成随机哈希
- `generate_keypair()`: 生成 secp256k1 密钥对
- `sign_message()`: ECDSA 签名
- `verify_and_recover()`: 签名验证与公钥恢复
- `public_key_to_address()`: 公钥转地址
- `secret_key_to_address()`: 私钥转地址

### wallet/account.rs - 钱包
- `Account`: 账户 (地址, 余额, nonce)
- `Wallet`: 钱包 (账户集合)
- `Transfer`: 转账结构
- `new_wallet()`: 创建新钱包
- `create_account()`: 创建账户
- `get_account()`: 获取账户
- `update_balance()`: 更新余额

### contract/vm.rs - 智能合约
- `Contract`: 合约结构
- `ExecutionResult`: 执行结果
- `LogEntry`: 日志条目
- `VM`: 虚拟机 (合约部署, 调用)
- `new_vm()`: 创建新虚拟机

### network/p2p.rs - P2P 网络
- `Network`: P2P 网络
- `NetworkConfig`: 网络配置
- `NetworkMessage`: 网络消息
- `PeerInfo`: 节点信息

## 开放端口

| 端口 | 用途 |
|------|------|
| 8545 | JSON-RPC HTTP API |
| 30303 | P2P 网络端口 (预留) |

## 依赖库

- **密码学**: sha2, secp256k1, hex, base64, rand
- **异步运行时**: tokio, futures
- **网络**: libp2p (tcp, noise, yamux, gossipsub)
- **HTTP服务器**: axum, tower, hyper
- **序列化**: serde, serde_json
- **工具**: chrono, thiserror, once_cell, log, env_logger
