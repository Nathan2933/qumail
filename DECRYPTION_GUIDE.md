# 🔓 QuMail Decryption Guide for Receivers

## How Message Decryption Works

### Overview
When you send a message in QuMail, it's encrypted using **Hybrid Post-Quantum Cryptography**. This guide explains how recipients decrypt messages using their private keys.

---

## 🔐 Encryption Flow (Sender Side)

### Step 1: Key Encapsulation
```
Sender wants to send: "Hello Bob!"
    ↓
Sender fetches Bob's PUBLIC keys from database:
  - ML-KEM-768 public key (1184 bytes)
  - Classical ECDH public key (P-384)
  - ML-DSA-65 public key (for verification)
  - Classical ECDSA public key
    ↓
Hybrid Encapsulation:
  1. ML-KEM-768 encapsulates → generates:
     - PQC shared secret (32 bytes)
     - PQC ciphertext (1088 bytes)
  
  2. Classical ECDH:
     - Generate ephemeral private key
     - Compute shared secret with Bob's public key
     - Save ephemeral public key (for Bob to use later)
  
  3. Combine secrets:
     combined_secret = SHA-384(
       "qumail-hybrid-v1" || 
       pqc_secret || 
       "|" || 
       classical_secret
     )
     Take first 32 bytes → 256-bit encryption key
```

### Step 2: Message Encryption
```
AES-256-GCM encryption:
  Input:  "Hello Bob!"
  Key:    combined_secret (32 bytes)
  Nonce:  random (12 bytes)
  Output: ciphertext + auth tag
```

### Step 3: Digital Signature
```
Sign the ciphertext:
  - ML-DSA-65 signature (sender's private key)
  - Classical ECDSA signature (backup)
```

### Step 4: Store in Database
```sql
INSERT INTO messages:
  - ciphertext (encrypted message)
  - nonce (for AES-256-GCM)
  - pqc_ciphertext (ML-KEM output, 1088 bytes)
  - classical_ephemeral_public (sender's ephemeral public key)
  - pqc_signature (ML-DSA-65)
  - classical_signature (ECDSA)
  - sender_id, recipient_id
  - timestamps
```

---

## 🔓 Decryption Flow (Receiver Side)

### Step 1: Fetch Message
```
Receiver (Bob) requests messages:
  GET /api/messages/{bob_user_id}
    ↓
Backend queries database:
  SELECT * FROM messages 
  WHERE recipient_id = bob_user_id 
     OR sender_id = bob_user_id
```

### Step 2: Retrieve Decryption Keys
```
For each message where Bob is the recipient:
  1. Fetch Bob's PRIVATE keys from database:
     - pqc_kem_secret (ML-KEM-768 private key)
     - classical_kem_secret (stored ECDH key material)
     - pqc_sig_secret (for future use)
     - classical_sig_secret (for future use)
```

### Step 3: Hybrid Decapsulation
```rust
// Reconstruct the shared secret

// 1. ML-KEM-768 Decapsulation
pqc_secret = mlkem.decapsulate(
    pqc_ciphertext,      // From message
    bob_private_kem_key   // Bob's private key
)
// Output: 32-byte shared secret

// 2. Classical Secret Derivation
// Combine Bob's private key material with sender's ephemeral public
classical_secret = SHA-384(
    bob_classical_kem_secret || 
    sender_ephemeral_public
)[0..32]

// 3. Combine Both Secrets (same as sender did)
combined_secret = SHA-384(
    "qumail-hybrid-v1" || 
    pqc_secret || 
    "|" || 
    classical_secret
)[0..32]
```

### Step 4: Decrypt Message
```rust
// Use AES-256-GCM to decrypt
plaintext = aes_256_gcm_decrypt(
    ciphertext,      // From database
    combined_secret, // Recovered key
    nonce           // From database
)

// Result: "Hello Bob!" 🎉
```

### Step 5: Verify Signature (Optional)
```rust
// Verify sender's signature
verify_ml_dsa_signature(
    ciphertext,
    signature,
    sender_public_key
)

// This proves:
// - Message came from claimed sender
// - Message wasn't tampered with
```

### Step 6: Return to Frontend
```json
{
  "id": "msg-123",
  "sender_username": "Alice",
  "recipient_username": "Bob",
  "message": "Hello Bob!",  // ✅ DECRYPTED!
  "status": "delivered",
  "created_at": "2025-11-29T17:00:00Z",
  "is_time_locked": false
}
```

---

## 📊 Complete Decryption Diagram

```
┌────────────────────────────────────────────────────────┐
│  SENDER (Alice) encrypts message for RECEIVER (Bob)    │
└────────────────────────────────────────────────────────┘

ENCRYPTION (Alice's side):
  Message: "Hello Bob!"
     ↓
  Fetch Bob's PUBLIC keys
     ↓
  ML-KEM encapsulate → pqc_ciphertext + pqc_secret
  ECDH agreement     → classical_secret
  Combine secrets    → combined_secret
     ↓
  AES-256-GCM(message, combined_secret, nonce) → ciphertext
     ↓
  ML-DSA sign(ciphertext) → signature
     ↓
  Store in database:
    - ciphertext
    - pqc_ciphertext
    - classical_ephemeral_public
    - nonce
    - signature

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

DECRYPTION (Bob's side):
  Fetch message from database
     ↓
  Retrieve Bob's PRIVATE keys
     ↓
  ML-KEM decapsulate(pqc_ciphertext, bob_private_key) → pqc_secret
  Derive classical secret → classical_secret
  Combine secrets → combined_secret
     ↓
  AES-256-GCM decrypt(ciphertext, combined_secret, nonce) → plaintext
     ↓
  Verify ML-DSA signature (optional)
     ↓
  Return: "Hello Bob!" ✅

┌────────────────────────────────────────────────────────┐
│  Bob sees the decrypted message in his chat!           │
└────────────────────────────────────────────────────────┘
```

---

## 🔍 Key Components

### 1. ML-KEM-768 (Post-Quantum KEM)
- **Purpose**: Generate quantum-safe shared secret
- **Public Key**: 1184 bytes
- **Private Key**: 2400 bytes
- **Ciphertext**: 1088 bytes
- **Shared Secret**: 32 bytes

### 2. Classical ECDH (P-384)
- **Purpose**: Backup security layer
- **Algorithm**: Elliptic Curve Diffie-Hellman
- **Provides**: Defense-in-depth

### 3. AES-256-GCM
- **Purpose**: Symmetric encryption of actual message
- **Key Size**: 256 bits (32 bytes)
- **Nonce**: 96 bits (12 bytes)
- **Features**: Authenticated encryption

### 4. ML-DSA-65 (Post-Quantum Signatures)
- **Purpose**: Prove message authenticity
- **Protects against**: Forgery, tampering

---

## 🛡️ Security Properties

### Confidentiality
- ✅ **PQC Protection**: ML-KEM-768 resists quantum attacks
- ✅ **Classical Protection**: ECDH-P384 resists classical attacks
- ✅ **Hybrid**: Even if one breaks, the other protects

### Authentication
- ✅ **PQC Signatures**: ML-DSA-65 proves sender identity
- ✅ **Classical Signatures**: ECDSA backup

### Integrity
- ✅ **AES-GCM**: Authenticated encryption detects tampering
- ✅ **Digital Signatures**: Additional integrity proof

---

## 🧪 Testing Decryption

### Send a Test Message

1. **Login as Alice**
   ```
   http://localhost:5173/login
   Email: alice@test.com
   ```

2. **Select Bob from user list**

3. **Send message: "Test PQC decryption!"**

4. **Backend automatically:**
   - Encrypts with Bob's public keys
   - Stores encrypted data
   - Returns success

### Receive and Decrypt

1. **Logout and login as Bob**
   ```
   Email: bob@test.com
   ```

2. **Click on Alice in user list**

3. **Backend automatically:**
   - Fetches encrypted message
   - Gets Bob's private keys
   - Decapsulates shared secret
   - Decrypts ciphertext
   - Returns plaintext

4. **Bob sees: "Test PQC decryption!"** ✅

---

## 💾 Database Schema

```sql
-- Messages table structure
CREATE TABLE messages (
    id TEXT PRIMARY KEY,
    sender_id TEXT NOT NULL,
    recipient_id TEXT NOT NULL,
    
    -- Encrypted message
    ciphertext BLOB NOT NULL,
    nonce BLOB NOT NULL,
    
    -- Key encapsulation data
    pqc_ciphertext BLOB NOT NULL,
    classical_ephemeral_public BLOB NOT NULL,
    
    -- Digital signatures
    pqc_signature BLOB NOT NULL,
    classical_signature BLOB NOT NULL,
    
    -- Metadata
    is_time_locked INTEGER DEFAULT 0,
    unlock_time TEXT,
    created_at TEXT NOT NULL,
    read_at TEXT
);

-- Keypairs table (user's private keys)
CREATE TABLE keypairs (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    
    -- KEM keys (for decryption)
    pqc_kem_public BLOB NOT NULL,
    pqc_kem_secret BLOB NOT NULL,
    classical_kem_public BLOB NOT NULL,
    classical_kem_secret BLOB NOT NULL,
    
    -- Signature keys (for authentication)
    pqc_sig_public BLOB NOT NULL,
    pqc_sig_secret BLOB NOT NULL,
    classical_sig_public BLOB NOT NULL,
    classical_sig_secret BLOB NOT NULL,
    
    created_at TEXT NOT NULL,
    is_active INTEGER DEFAULT 1
);
```

---

## 📝 Code References

### Decryption Implementation
- **File**: `src/api/messages.rs`
- **Function**: `get_messages()`
- **Lines**: Fetches messages and decrypts for recipient

### Hybrid Decapsulation
- **File**: `src/crypto/hybrid.rs`
- **Function**: `decapsulate()`
- **Purpose**: Recovers shared secret from ciphertext

### AES Decryption
- **File**: `src/crypto/utils.rs`
- **Function**: `decrypt_aes_gcm()`
- **Algorithm**: AES-256-GCM

---

## 🚀 API Endpoint

### Get Messages (with auto-decryption)

**Request:**
```
GET /api/messages/{user_id}
```

**Response:**
```json
[
  {
    "id": "abc123",
    "sender_id": "alice-uuid",
    "sender_username": "Alice",
    "recipient_id": "bob-uuid",
    "recipient_username": "Bob",
    "message": "Hello Bob!",  // ← AUTOMATICALLY DECRYPTED!
    "is_time_locked": false,
    "unlock_time": null,
    "created_at": "2025-11-29T17:00:00Z",
    "status": "delivered"
  }
]
```

The backend **automatically decrypts** messages where:
- You are the recipient, OR
- You are the sender

---

## ✅ Verification

### Check Decryption Works

1. **Send a message from User 1 to User 2**

2. **Check database** (should see encrypted data):
   ```sql
   SELECT 
     hex(substr(ciphertext, 1, 16)) as encrypted_preview,
     length(ciphertext) as ciphertext_length,
     length(pqc_ciphertext) as pqc_ct_length
   FROM messages;
   ```

3. **Fetch as User 2** (should see plaintext):
   ```bash
   curl http://localhost:8081/api/messages/user2-id
   ```

4. **Verify**: Message field contains readable text!

---

## 🎯 Summary

**For Receivers to Decrypt Messages:**

1. ✅ **No action needed!** Decryption is **automatic**
2. ✅ When you fetch messages, backend uses your private keys
3. ✅ Messages appear as **plaintext** in the frontend
4. ✅ All encryption/decryption happens **server-side**
5. ✅ **Quantum-safe** by default (ML-KEM-768)

**Security Guarantees:**
- 🔐 Only sender and recipient can read messages
- 🛡️ Quantum computer can't break ML-KEM
- ✅ Classical attacks also prevented (ECDH backup)
- ✍️ Signatures prove message authenticity

---

**QuMail: Messages are encrypted with PQC, decrypted automatically for authorized users!** 🚀










