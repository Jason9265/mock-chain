# Mock Chain API Documentation

Private Blockchain Node API for authentication and traceability operations.

## Base Info

- **Base URL**: `http://localhost:8545`
- **Content-Type**: `application/json`

## Common Response Format

```json
{
  "success": true,
  "data": { ... },
  "error": null
}
```

---

## Account Management

### Create Account

Create a new account (wallet address).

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

### Get Account Balance

**Endpoint**: `GET /account/{address}/balance`

**Response**:
```json
{
  "success": true,
  "data": 10000
}
```

### Get All Accounts

**Endpoint**: `GET /accounts`

---

## Product Anti-Counterfeit / Traceability

### Register Product

Register product information on the blockchain for anti-counterfeit and traceability.

**Endpoint**: `POST /product/register`

**Request Body**:
```json
{
  "product_id": "prod001",
  "product_name": "A Vase",
  "price": 1000,
  "owner": "Jason F",
  "location": "Fuzhou",
  "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e",
  "details": "{\"material\": \"ceramic\", \"height\": \"30cm\"}"
}
```

**Fields**:
| Field | Type | Required | Description |
|-------|------|----------|-------------|
| product_id | string | Yes | Unique product identifier |
| product_name | string | Yes | Product name |
| price | integer | Yes | Product price |
| owner | string | Yes | Product owner |
| location | string | Yes | Product location |
| issuer | string | Yes | Issuer address |
| details | string | No | Additional info (JSON) |

**Response**:
```json
{
  "success": true,
  "data": {
    "product_id": "prod001",
    "product_name": "A Vase",
    "price": 1000,
    "owner": "Jason F",
    "location": "Fuzhou",
    "details": null,
    "registered_at": "2024-01-01T00:00:00Z",
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }
}
```

### Verify Product

Verify if a product is registered on the blockchain.

**Endpoint**: `POST /product/verify`

**Request Body**:
```json
{
  "product_id": "prod001"
}
```

**Response (Product Registered)**:
```json
{
  "success": true,
  "data": {
    "exists": true,
    "valid": true,
    "tx_hash": "a1b2c3d4...",
    "content_hash": "e5f6g7h8...",
    "timestamp": "2024-01-01T00:00:00Z",
    "message": "Product registered"
  }
}
```

**Response (Product Not Found)**:
```json
{
  "success": true,
  "data": {
    "exists": false,
    "valid": false,
    "tx_hash": "",
    "content_hash": "",
    "timestamp": null,
    "message": "Product not found"
  }
}
```

### Update Product

Update product information (owner, location, price, etc).

**Endpoint**: `POST /product/update`

**Request Body**:
```json
{
  "product_id": "prod001",
  "owner": "Li Si",
  "location": "Beijing",
  "price": 2000,
  "details": "{\"status\": \"sold\"}",
  "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
}
```

**Fields**:
| Field | Type | Required | Description |
|-------|------|----------|-------------|
| product_id | string | Yes | Product ID to update |
| owner | string | No | New owner |
| location | string | No | New location |
| price | integer | No | New price |
| details | string | No | New details |
| issuer | string | Yes | Original issuer (must match) |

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

**Notes**:
- Only the original `issuer` can update the product
- Each update creates a new blockchain transaction, preserving complete history

### Get All Products

Get all products registered on the blockchain.

**Endpoint**: `GET /products`

**Response**:
```json
{
  "success": true,
  "data": [
    {
      "product_id": "prod001",
      "product_name": "A Vase",
      "price": 1000,
      "owner": "Jason F",
      "location": "Fuzhou",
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

## Data Record

### Create Data Record

Store arbitrary data (text, JSON, image, etc) on the blockchain.

**Endpoint**: `POST /record`

**Request Body**:
```json
{
  "content_type": "json",
  "content": "{\"certificate\": \"degree\", \"name\": \"John Doe\"}",
  "metadata": "{\"issuer\": \"University\"}",
  "creator": "b4f27e520c5437078eda014e5a79a76600de7d2e"
}
```

**Fields**:
| Field | Type | Required | Description |
|-------|------|----------|-------------|
| content_type | string | Yes | Content type: text, json, image |
| content | string | Yes | Data content |
| metadata | string | No | Metadata |
| creator | string | Yes | Creator address |

### Verify Data Record

Verify if data exists on blockchain and has not been tampered with.

**Endpoint**: `POST /record/verify`

**Request Body (Verify Existence Only)**:
```json
{
  "tx_hash": "a1b2c3d4..."
}
```

**Request Body (Verify Content Integrity)**:
```json
{
  "tx_hash": "a1b2c3d4...",
  "content": "original content"
}
```

---

## Test Cases

### curl Command Examples

```bash
# 1. Create account
curl -X POST http://localhost:8545/account/create

# 2. Register product (anti-counterfeit/traceability)
curl -X POST http://localhost:8545/product/register \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "prod001",
    "product_name": "A Vase",
    "price": 1000,
    "owner": "Jason F",
    "location": "Fuzhou",
    "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }'

# 3. Verify product
curl -X POST http://localhost:8545/product/verify \
  -H "Content-Type: application/json" \
  -d '{"product_id": "prod001"}'

# 4. Get all products
curl -X GET http://localhost:8545/products

# 5. Update product (requires original issuer)
curl -X POST http://localhost:8545/product/update \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "prod001",
    "owner": "Li Si",
    "price": 2000,
    "issuer": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }'

# 6. Create data record
curl -X POST http://localhost:8545/record \
  -H "Content-Type: application/json" \
  -d '{
    "content_type": "json",
    "content": "{\"event\": \"contract signed\", \"parties\": [\"A\", \"B\"]}",
    "creator": "b4f27e520c5437078eda014e5a79a76600de7d2e"
  }'

# 7. Verify data record (use returned tx_hash)
curl -X POST http://localhost:8545/record/verify \
  -H "Content-Type: application/json" \
  -d '{"tx_hash": "returned_tx_hash"}'
```

### Complete Test Flow (JavaScript)

```javascript
const BASE_URL = 'http://localhost:8545';

async function test() {
  // 1. Create account
  const accountRes = await fetch(`${BASE_URL}/account/create`, {
    method: 'POST'
  });
  const account = await accountRes.json();
  const issuer = account.data.address;
  console.log('Account address:', issuer);

  // 2. Register product
  const productRes = await fetch(`${BASE_URL}/product/register`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      product_id: 'prod001',
      product_name: 'A Vase',
      price: 1000,
      owner: 'Jason F',
      location: 'Fuzhou',
      issuer: issuer
    })
  });
  const product = await productRes.json();
  console.log('Product registered:', product.data);

  // 3. Verify product
  const verifyRes = await fetch(`${BASE_URL}/product/verify`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ product_id: 'prod001' })
  });
  const verify = await verifyRes.json();
  console.log('Verification result:', verify.data.message);

  // 4. Get all products
  const productsRes = await fetch(`${BASE_URL}/products`);
  const products = await productsRes.json();
  console.log('All products:', products.data);

  // 5. Update product
  const updateRes = await fetch(`${BASE_URL}/product/update`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      product_id: 'prod001',
      owner: 'Li Si',
      price: 2000,
      issuer: issuer
    })
  });
  const update = await updateRes.json();
  console.log('Product updated:', update.data);
}

test();
```

---

## Error Response

```json
{
  "success": false,
  "data": null,
  "error": "Error message here"
}
```
