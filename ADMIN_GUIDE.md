# Admin Guide - Crypto Mode Management

## 🔐 Admin Features

QuMail now supports **multiple cryptography modes** that can be switched by an admin user:

### **Crypto Modes Available:**

1. **Post-Quantum (PQC)**
   - ML-KEM-768 (Lattice-based key encapsulation)
   - ML-DSA Dilithium3 (Lattice-based signatures)
   - ✅ Quantum-safe
   - ⚡ Modern NIST standard

2. **Classical**
   - RSA-equivalent (ECDH P-384)
   - DSA-equivalent (ECDSA P-384)
   - ✅ Well-tested
   - ⚠️ Vulnerable to quantum computers

3. **Hybrid** *(Recommended)*
   - Both PQC + Classical combined
   - ✅ Maximum security
   - ✅ Quantum-safe + battle-tested

---

## 👤 Default Admin Account

**Username:** `admin`  
**Email:** `admin@qumail.local`  
**Password:** `admin123`

⚠️ **IMPORTANT:** Change this password immediately after first login!

---

## 📡 Admin API Endpoints

### Get Current Crypto Mode
```bash
GET http://localhost:8081/api/admin/crypto-mode

Response:
{
  "current_mode": "Hybrid",
  "last_updated": "2025-12-02T09:00:00Z",
  "updated_by": "admin"
}
```

### Set Crypto Mode
```bash
POST http://localhost:8081/api/admin/crypto-mode
Content-Type: application/json

{
  "mode": "PostQuantum",
  "reason": "Testing quantum-safe encryption"
}

Response:
{
  "message": "Crypto mode updated successfully",
  "previous_mode": "Hybrid",
  "new_mode": "PostQuantum",
  "updated_by": "admin",
  "updated_at": "2025-12-02T09:05:00Z"
}
```

Valid modes: **"PostQuantum"**, **"Classical"**, **"Hybrid"**

### Get Mode Change History
```bash
GET http://localhost:8081/api/admin/crypto-mode/history

Response:
[
  {
    "id": 1,
    "previous_mode": "Hybrid",
    "new_mode": "PostQuantum",
    "changed_by": "admin",
    "changed_at": "2025-12-02T09:05:00Z",
    "reason": "Testing quantum-safe encryption"
  }
]
```

### Get System Statistics
```bash
GET http://localhost:8081/api/admin/stats

Response:
{
  "users": {
    "total": 5,
    "admins": 1,
    "regular": 4
  },
  "messages": {
    "total": 42
  },
  "crypto": {
    "current_mode": "Hybrid"
  }
}
```

---

## 🔄 How Crypto Mode Affects System

### When Mode is Changed:

1. **New user registrations** generate keys based on selected mode
2. **New messages** are encrypted using selected mode
3. **Existing messages** remain encrypted with their original mode
4. **Change is logged** in audit trail

### Security Implications:

| Mode | Quantum Safe? | Performance | Use Case |
|------|---------------|-------------|----------|
| **PostQuantum** | ✅ Yes | Medium | Future-proof communications |
| **Classical** | ❌ No | Fast | Legacy compatibility |
| **Hybrid** | ✅ Yes | Slower | Maximum security |

---

## 🗂️ Database Tables

### system_config
Stores current crypto mode and other system settings.

```sql
SELECT * FROM system_config WHERE config_key = 'crypto_mode';
```

### crypto_mode_audit
Tracks all crypto mode changes for compliance.

```sql
SELECT * FROM crypto_mode_audit ORDER BY changed_at DESC;
```

### users (role column added)
Users now have roles: `'user'` or `'admin'`

```sql
SELECT username, email, role FROM users WHERE role = 'admin';
```

---

## 🔧 Administration Tasks

### Promote User to Admin
```sql
UPDATE users SET role = 'admin' WHERE email = 'user@example.com';
```

### Check Current Crypto Mode
```bash
curl http://localhost:8081/api/admin/crypto-mode
```

### Switch to Post-Quantum Only
```bash
curl -X POST http://localhost:8081/api/admin/crypto-mode \
  -H "Content-Type: application/json" \
  -d '{
    "mode": "PostQuantum",
    "reason": "Quantum computer threat detected"
  }'
```

### View Audit Trail
```bash
curl http://localhost:8081/api/admin/crypto-mode/history
```

---

## 🛡️ Best Practices

1. **Default to Hybrid Mode**
   - Provides both quantum-safety and classical fallback
   - Best for most use cases

2. **Use PostQuantum Mode**
   - When quantum threat is imminent
   - For highly sensitive communications
   - For future-proof archives

3. **Use Classical Mode**
   - Only for legacy system compatibility
   - When performance is critical
   - For non-sensitive data

4. **Audit Regularly**
   - Check crypto mode changes weekly
   - Review who made changes and why
   - Ensure changes align with security policy

5. **Update Passwords**
   - Change default admin password immediately
   - Use strong, unique passwords
   - Enable 2FA (when implemented)

---

## 📊 Monitoring

### Check System Health
```bash
curl http://localhost:8081/api/security/status
```

### View Statistics
```bash
curl http://localhost:8081/api/admin/stats
```

---

## 🚨 Security Notes

- Admin endpoints should be behind authentication (JWT)
- Rate limit admin API calls
- Log all admin actions
- Regular security audits
- Keep backup of audit logs

---

**Built with 🦀 Rust | Quantum-Safe & Classical Crypto**

