# 🧪 Quick Decryption Test Guide

## Step-by-Step Test

### 1️⃣ **Start Application** (if not running)
```bash
# Backend
$env:DATABASE_URL="sqlite://E:\PQC\qumail.db"
$env:PORT="8081"
.\target\release\qumail.exe

# Frontend (separate terminal)
cd frontend
npm run dev
```

---

### 2️⃣ **Create Test Users** (if needed)
Open: `http://localhost:5173`

**User 1 (Alice):**
- Username: `alice`
- Email: `alice@test.com`
- Password: `password123`

**User 2 (Bob):**
- Username: `bob`  
- Email: `bob@test.com`
- Password: `password123`

---

### 3️⃣ **Send Encrypted Message**

1. **Login as Alice**
2. **Click "Bob" in user list**
3. **Type message**: `"Testing PQC encryption and decryption! 🔐"`
4. **Click "Send"**
5. ✅ See success message

**What happens behind the scenes:**
```
Your message
  ↓ Fetch Bob's public keys
  ↓ ML-KEM-768 encapsulation
  ↓ AES-256-GCM encryption
  ↓ ML-DSA-65 signature
  ↓ Stored encrypted in database
```

---

### 4️⃣ **Receive and Decrypt**

1. **Click "Logout"**
2. **Login as Bob**
3. **Click "Alice" in user list**
4. ✅ **See the message decrypted!**

**What happens automatically:**
```
Backend fetches encrypted message
  ↓ Gets Bob's private keys
  ↓ ML-KEM-768 decapsulation
  ↓ Recovers shared secret
  ↓ AES-256-GCM decryption
  ↓ Verifies signature
  ↓ Returns plaintext to Bob
```

---

### 5️⃣ **Verify Encryption in Database**

```bash
# Open SQLite database
sqlite3 qumail.db

# Check encrypted message (should be unreadable)
SELECT 
  sender_id,
  recipient_id,
  hex(substr(ciphertext, 1, 20)) as encrypted_preview,
  length(ciphertext) as size,
  length(pqc_ciphertext) as pqc_size,
  created_at
FROM messages;

# Exit
.quit
```

**You should see:**
- `encrypted_preview`: Random hex (not readable)
- `size`: Varies (encrypted message size)
- `pqc_size`: 1088 bytes (ML-KEM-768 ciphertext)

---

### 6️⃣ **Send Reply**

**Still logged in as Bob:**
1. **Type**: `"Got it Alice! PQC works! 🚀"`
2. **Check "⏰ Time-lock (1 hour)"** (optional)
3. **Click "Send"**
4. ✅ See success

---

### 7️⃣ **View Conversation**

**Switch back to Alice:**
1. **Logout**
2. **Login as Alice**
3. **Click "Bob"**
4. ✅ **See full conversation decrypted!**

```
[Alice] Testing PQC encryption and decryption! 🔐
        Status: ✓✓ Read
        [Lock icon] 17:30

[Bob]   Got it Alice! PQC works! 🚀
        Status: ✓ Sent
        [Clock icon] [Lock icon] 17:31
```

---

## 🔍 Verification Checklist

- [ ] **Encryption**: Message sent successfully
- [ ] **Storage**: Database contains encrypted data (not readable)
- [ ] **Decryption**: Recipient sees plaintext
- [ ] **Signatures**: No "failed" messages
- [ ] **Status**: Shows "sent" → "delivered" → "read"
- [ ] **PQC Indicators**: 🔐 icon on messages
- [ ] **Time-lock**: ⏰ icon if enabled
- [ ] **Real-time**: Messages appear within 3 seconds

---

## 📊 Expected Behavior

### ✅ Correct Behavior:
- Messages appear as **readable text**
- Lock icon 🔒 shows encryption
- Status updates (✓ sent, ✓✓ delivered/read)
- Success notification appears
- No error messages

### ❌ If You See:
- `"[Encrypted]"` → Decryption failed, check keys
- `"[Decryption Failed]"` → Wrong keys or corrupted data
- `"[Decapsulation Failed]"` → ML-KEM issue
- `"[No Keys Found]"` → User has no keypairs

---

## 🐛 Debugging

### Check Backend Logs
Look for in the backend terminal:
```
✅ ML-KEM decapsulation successful
✅ Hybrid decapsulation: PQC secret 32 bytes, Classical secret 32 bytes
✅ Combined: 32 bytes
```

### Check Frontend Console (F12)
```
✅ Message sent to bob!
✅ Fetched 2 messages
✅ Message status: delivered
```

### Test API Directly
```bash
# Get messages for user
curl http://localhost:8081/api/messages/[user-id-here]

# Should return JSON with decrypted "message" field
```

---

## 🎯 Success Criteria

You know decryption works when:

1. ✅ **Send a message** → Shows as readable text for sender
2. ✅ **Recipient logs in** → Sees the message as readable text
3. ✅ **Database check** → Shows encrypted binary data
4. ✅ **No error messages** → All decryption automatic
5. ✅ **Status updates** → Messages marked as delivered/read

---

## 🔐 What's Happening

```
ENCRYPTION (Sender):
  Plaintext → ML-KEM encap → Combine secrets → AES-256-GCM → Ciphertext
                                                    ↓
                                               [DATABASE]
                                                    ↓
DECRYPTION (Receiver):
  Ciphertext → ML-KEM decap → Combine secrets → AES-256-GCM → Plaintext
```

**Key Point**: The same `combined_secret` must be derived on both sides!
- **Sender**: Uses recipient's public keys to create secret
- **Recipient**: Uses their private keys to recover same secret

---

## 💡 Quick Troubleshooting

| Issue | Solution |
|-------|----------|
| Message shows "[Encrypted]" | User is not sender or recipient |
| Message shows "[Decryption Failed]" | Check nonce/ciphertext integrity |
| Message shows "[No Keys Found]" | Re-register user (creates keys) |
| Backend error "HKDF fill failed" | Already fixed (using SHA-384 now) |
| "Access denied" error | Backend already running, restart it |
| Messages don't appear | Check frontend is polling every 3s |

---

## ✅ Complete Test Result

If you can:
1. ✅ Send a message as Alice
2. ✅ Login as Bob and see it decrypted
3. ✅ Send a reply as Bob
4. ✅ See full conversation as Alice

**Then your PQC encryption/decryption is working perfectly!** 🎉

---

**URL to Test**: `http://localhost:5173`

**Backend Status**: `http://localhost:8081/api/health`

**Users API**: `http://localhost:8081/api/users`










