# Mock Chain API 文档

私有区块链节点 API 文档，支持认证和溯源操作。

## 基础信息

- **Base URL**: `http://localhost:8545`
- **Content-Type**: `application/json`

## 通用响应格式

```json
{
  "success": true,
  "data": { ... },
  "error": null
}
```

---

## 账户管理

### 创建账户

创建新账户（钱包地址）。

**Endpoint**: `POST /account/create`

**Response**:
```json
{
  "success": true,
  "data": {
    "address": "b4f27e520c5437078eda014e5a79a76600de7d2e",
    "balance": 0,
    "nonce": 0
  }
}
```

### 获取账户余额

**Endpoint**: `GET /account/{address}/balance`

**Response**:
```json
{
  "success": true,
  "data": 10000
}
```

### 获取所有账户

**Endpoint**: `GET /accounts`

---

## 商品防伪/溯源

### 注册商品

在区块链上登记商品信息，用于防伪溯源。

**Endpoint**: `POST /product/register`

**Request Body**:
```json
{
  "product_id": "prod001",
  "product_name": "一个花瓶",
  "price": 1000,
  "owner": "Jason F",
  "location": "福州",
  "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e",
  "details": "{\"material\": \"陶瓷\", \"height\": \"30cm\"}"
}
```

**字段说明**:
| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| product_id | string | 是 | 商品唯一标识 |
| product_name | string | 是 | 商品名称 |
| price | integer | 是 | 商品价格 |
| owner | string | 是 | 商品所有者 |
| location | string | 是 | 商品位置/产地 |
| issuer | string | 是 | 发行者地址 |
| details | string | 否 | 额外信息(JSON) |

**Response**:
```json
{
  "success": true,
  "data": {
    "product_id": "prod001",
    "product_name": "一个花瓶",
    "price": 1000,
    "owner": "Jason F",
    "location": "福州",
    "details": null,
    "registered_at": "2024-01-01T00:00:00Z",
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }
}
```

### 验证商品

验证商品是否已在区块链上登记。

**Endpoint**: `POST /product/verify`

**Request Body**:
```json
{
  "product_id": "prod001"
}
```

**Response (商品已登记)**:
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": true,
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "timestamp": "2024-01-01T00:00:00Z",
    "message": "Product registered (商品已登记)"
  }
}
```

**Response (商品未登记)**:
```json
{
  "success": true,
  "data": {
    "exists": false,
    "valid": false,
    "tx_hash": "",
    "content_hash": "",
    "timestamp": null,
    "message": "Product not found (商品未登记)"
  }
}
```

### 更新商品

更新商品信息（owner、location、price等）。

**Endpoint**: `POST /product/update`

**Request Body**:
```json
{
  "product_id": "prod001",
  "owner": "李四",
  "location": "北京",
  "price": 2000,
  "details": "{\"status\": \"已售出\"}",
  "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
}
```

**字段说明**:
| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| product_id | string | 是 | 要更新的商品ID |
| owner | string | 否 | 新所有者 |
| location | string | 否 | 新位置 |
| price | integer | 否 | 新价格 |
| details | string | 否 | 新详情 |
| issuer | string | 是 | 原发行者（需匹配） |

**Response**:
```json
{
  "success": true,
  "data": {
    "product_id": "prod001",
    "updated_fields": ["owner", "price"],
    "tx_hash": "a1b2c3d4...",
    "timestamp": "2024-01-02T00:00:00Z"
  }
}
```

**说明**:
- 只有原 `issuer` 才能更新商品
- 每次更新会创建新的区块链交易，记录完整变更历史

### 查询所有商品

获取区块链上所有已登记的商品。

**Endpoint**: `GET /products`

**Response**:
```json
{
  "success": true,
  "data": [
    {
      "product_id": "prod001",
      "product_name": "一个花瓶",
      "price": 1000,
      "owner": "Jason F",
      "location": "福州",
      "details": null,
      "registered_at": "2024-01-01T00:00:00Z",
      "tx_hash": "a1b2c3d4...",
      "content_hash": "e5f6g7h8...",
      "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
    }
  ]
}
```

---

## 数据存证

### 创建数据存证

将任意数据（文本、JSON、图片等）存证到区块链。

**Endpoint**: `POST /record`

**Request Body**:
```json
{
  "content_type": "json",
  "content": "{\"certificate\": \"毕业证书\", \"name\": \"张三\"}",
  "metadata": "{\"issuer\": \"某大学\"}",
  "creator": "b4f27e520c5437078eda014e5a79a76600de7d2e"
}
```

**字段说明**:
| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| content_type | string | 是 | 内容类型: text, json, image |
| content | string | 是 | 存证内容 |
| metadata | string | 否 | 元数据 |
| creator | string | 是 | 创建者地址 |

### 验证数据存证

验证存证数据是否存在且未被篡改。

**Endpoint**: `POST /record/verify`

**Request Body (仅验证存在)**:
```json
{
  "tx_hash": "a1b2c3d4..."
}
```

**Request Body (验证完整性)**:
```json
{
  "tx_hash": "a1b2c3d4...",
  "content": "原始内容"
}
```

---

## 测试用例

### curl 命令示例

```bash
# 1. 创建账户
curl -X POST http://localhost:8545/account/create

# 2. 注册商品 (防伪溯源)
curl -X POST http://localhost:8545/product/register \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "prod001",
    "product_name": "一个花瓶",
    "price": 1000,
    "owner": "Jason F",
    "location": "福州",
    "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }'

# 3. 验证商品
curl -X POST http://localhost:8545/product/verify \
  -H "Content-Type: application/json" \
  -d '{"product_id": "prod001"}'

# 4. 查询所有商品
curl -X GET http://localhost:8545/products

# 5. 更新商品 (需要原发行者)
curl -X POST http://localhost:8545/product/update \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "prod001",
    "owner": "李四",
    "price": 2000,
    "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }'

# 6. 创建数据存证
curl -X POST http://localhost:8545/record \
  -H "Content-Type: application/json" \
  -d '{
    "content_type": "json",
    "content": "{\"event\": \"签订合同\", \"parties\": [\"A\", \"B\"]}",
    "creator": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }'

# 7. 验证数据存证 (使用返回的 tx_hash)
curl -X POST http://localhost:8545/record/verify \
  -H "Content-Type: application/json" \
  -d '{"tx_hash": "返回的tx_hash"}'
```

### 完整测试流程 (JavaScript)

```javascript
const BASE_URL = 'http://localhost:8545';

async function test() {
  // 1. 创建账户
  const accountRes = await fetch(`${BASE_URL}/account/create`, {
    method: 'POST'
  });
  const account = await accountRes.json();
  const issuer = account.data.address;
  console.log('账户地址:', issuer);

  // 2. 注册商品
  const productRes = await fetch(`${BASE_URL}/product/register`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      product_id: 'prod001',
      product_name: '一个花瓶',
      price: 1000,
      owner: 'Jason F',
      location: '福州',
      issuer: issuer
    })
  });
  const product = await productRes.json();
  console.log('商品注册成功:', product.data);

  // 3. 验证商品
  const verifyRes = await fetch(`${BASE_URL}/product/verify`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ product_id: 'prod001' })
  });
  const verify = await verifyRes.json();
  console.log('商品验证结果:', verify.data.message);

  // 4. 查询所有商品
  const productsRes = await fetch(`${BASE_URL}/products`);
  const products = await productsRes.json();
  console.log('所有商品:', products.data);

  // 5. 更新商品
  const updateRes = await fetch(`${BASE_URL}/product/update`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      product_id: 'prod001',
      owner: '李四',
      price: 2000,
      issuer: issuer
    })
  });
  const update = await updateRes.json();
  console.log('商品更新成功:', update.data);
}

test();
```

---

## 错误响应

```json
{
  "success": false,
  "data": null,
  "error": "Error message here"
}
```
