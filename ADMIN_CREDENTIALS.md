# 🔐 Admin System Credentials & Access

## ⚠️ IMPORTANT: Separate Admin System

The admin system is **completely separate** from regular users. Admins do not exist in the user database.

---

## 👤 **Admin Login Credentials**

### **Access URL:**
```
http://localhost:5173/admin-login
```

### **Credentials:**
```
Username: systemadmin
Password: Admin@QuMail2025!
```

⚠️ **These are hardcoded admin credentials for system administration only.**

---

## 🎯 **Admin Dashboard Features**

Once logged in, admins have access to:

### 1. **System Statistics**
   - Total users count
   - Total messages count
   - Current cryptography mode

### 2. **Crypto Mode Control**
   - Switch between 3 modes:
     - **Post-Quantum** (ML-KEM + ML-DSA) - Quantum-safe ✅
     - **Classical** (RSA + DSA) - Traditional 🔒
     - **Hybrid** (Both combined) - Maximum security ⚡
   
### 3. **Mode Change History**
   - View all crypto mode changes
   - See who changed what and when
   - Audit trail for compliance

### 4. **Full System Control**
   - Real-time system monitoring
   - Configuration management
   - Security oversight

---

## 🚀 **How to Access Admin Dashboard**

### Step 1: Open Admin Login
```
http://localhost:5173/admin-login
```

### Step 2: Enter Credentials
- Username: `systemadmin`
- Password: `Admin@QuMail2025!`

### Step 3: Access Control Panel
You'll be redirected to: `http://localhost:5173/admin-dashboard`

---

## 🔄 **Switching Crypto Modes**

### Via Admin Dashboard (Recommended):
1. Login to admin dashboard
2. Select desired mode (PostQuantum/Classical/Hybrid)
3. Optionally add a reason
4. Click "Switch to [Mode]"
5. Mode changes immediately for new messages

### Via API:
```bash
# Get current mode
curl http://localhost:8081/api/admin/crypto-mode

# Change mode
curl -X POST http://localhost:8081/api/admin/crypto-mode \
  -H "Content-Type: application/json" \
  -d '{
    "mode": "PostQuantum",
    "reason": "Quantum threat detected"
  }'
```

---

## 🛡️ **Crypto Modes Explained**

### **Post-Quantum (PQC)**
```
Algorithms: ML-KEM-768 + ML-DSA (Dilithium3)
Security:   ✅ Quantum-safe
Speed:      ⚡ Medium
Use case:   Future-proof communications
```

### **Classical**
```
Algorithms: RSA + DSA (ECDH/ECDSA P-384)
Security:   ❌ Vulnerable to quantum computers
Speed:      ⚡⚡ Fast
Use case:   Legacy compatibility
```

### **Hybrid (Recommended)**
```
Algorithms: PQC + Classical combined
Security:   ✅ Maximum security (both algorithms)
Speed:      ⚡ Slower
Use case:   Production environments
```

---

## 📊 **API Endpoints**

### Admin Authentication:
```bash
POST /api/admin-auth/login
{
  "username": "systemadmin",
  "password": "Admin@QuMail2025!"
}
```

### System Stats:
```bash
GET /api/admin/stats
```

### Crypto Mode Management:
```bash
GET  /api/admin/crypto-mode          # Get current mode
POST /api/admin/crypto-mode          # Change mode
GET  /api/admin/crypto-mode/history  # View history
```

---

## 🔒 **Security Notes**

1. **Admin ≠ Regular User**
   - Admin credentials are separate and hardcoded
   - Admins cannot login as regular users
   - Regular users cannot access admin panel

2. **No Database Admin User**
   - Admin accounts are NOT stored in the database
   - This prevents privilege escalation attacks
   - Admin credentials are in the code

3. **Change in Production**
   - For production, change the hardcoded credentials in:
   - File: `src/api/admin_auth.rs`
   - Lines 13-14

4. **JWT Tokens**
   - Admin JWT tokens expire after 24 hours
   - Stored in localStorage as 'admin_token'
   - Separate from user tokens

---

## 🧪 **Testing**

### Test Admin Login:
```bash
curl -X POST http://localhost:8081/api/admin-auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "username": "systemadmin",
    "password": "Admin@QuMail2025!"
  }'
```

Expected: JWT token in response

### Test Mode Change:
```bash
# Login first, get token, then:
curl -X POST http://localhost:8081/api/admin/crypto-mode \
  -H "Content-Type: application/json" \
  -d '{"mode": "PostQuantum", "reason": "Testing"}'
```

---

## 🎯 **Quick Access Links**

- **Admin Login:** http://localhost:5173/admin-login
- **Admin Dashboard:** http://localhost:5173/admin-dashboard
- **User Login:** http://localhost:5173/login
- **API Health:** http://localhost:8081/api/health

---

## ⚠️ **Important Notes**

1. **Regular users cannot be admins**
   - The old "admin@qumail.local" user is just a regular user
   - True admin access is via the separate admin login

2. **Mode changes affect new operations only**
   - Existing messages remain in their original mode
   - New user registrations use current mode
   - New messages use current mode

3. **Audit trail is permanent**
   - All mode changes are logged
   - Cannot be deleted
   - Includes timestamp, user, and reason

---

**System Administrator Access - Use Responsibly! 🔐**

---

## 📞 **Support**

For admin access issues:
1. Verify credentials match exactly
2. Check if backend is running on port 8081
3. Check browser console for errors
4. Verify admin-auth API is accessible

---

**Built with 🦀 Rust | Quantum-Safe & Classical Crypto | Admin Controlled**

