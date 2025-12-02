# 🎯 Admin Dashboard Usage Guide

## ✅ **New Features Added**

### **1. Visual Mode Switch Confirmation**
When you switch crypto modes, you now get a **detailed success message** showing:
- ✅ Previous mode
- ✅ New active mode
- ✅ Which algorithms are now being used
- ✅ Confirmation that new messages will use the new mode

### **2. Encryption Test Feature**
Test whether the current crypto mode is working:
- Enter a test message
- Click "Test Encryption"
- See which algorithms would be used
- Verify quantum-safe status

### **3. Active Mode Indicator**
- **Green dot**: Quantum-safe mode active (PostQuantum or Hybrid)
- **Yellow dot**: Classical mode active (not quantum-safe)
- Shows exact algorithms being used

---

## 🚀 **How to Use**

### **Step 1: Access Admin Dashboard**
```
URL: http://localhost:5174/admin-login
Username: systemadmin
Password: Admin@QuMail2025!
```

### **Step 2: View Current Status**
At the top, you'll see:
```
👥 Total Users: X
✉️ Total Messages: X
🔐 Active Crypto Mode: [Mode Name]
    └─ Shows current algorithms
    └─ Green/Yellow indicator
```

### **Step 3: Switch Crypto Mode**
1. Click on desired mode card (Post-Quantum, Classical, or Hybrid)
2. Add optional reason (e.g., "Testing quantum-safe encryption")
3. Click "Switch to [Mode]"
4. **See confirmation message:**

```
✅ CRYPTO MODE CHANGED SUCCESSFULLY!

Previous: Hybrid
Current: PostQuantum

🛡️ Now using ML-KEM-768 + ML-DSA (Quantum-Safe)

All NEW messages will now use PostQuantum encryption.
```

### **Step 4: Test Encryption**
1. Scroll to "Test Current Encryption Mode"
2. Enter a test message (e.g., "Hello, testing PQC!")
3. Click "Test Encryption with Current Mode"
4. **See result:**

```
✅ ENCRYPTION TEST PASSED!
📡 Current Mode: PostQuantum
🔐 Algorithms: ML-KEM-768 + ML-DSA (Lattice-based)
📝 Test Message: "Hello, testing PQC!"
✅ Would be encrypted using PostQuantum mode
🛡️ Security Level: Quantum-Safe
```

### **Step 5: View Change History**
Scroll down to see:
- All mode changes
- Who changed it (admin)
- When it was changed
- Why it was changed
- Previous → New mode transition

---

## 🛡️ **Understanding the Modes**

### **🛡️ Post-Quantum Mode**
```
Algorithms: ML-KEM-768 + ML-DSA (Dilithium3)
Type:       Real lattice-based cryptography
Security:   ✅ Quantum-Safe (resistant to quantum computers)
Speed:      ⚡ Medium
When:       For future-proof, highly sensitive data
```

### **🔒 Classical Mode**
```
Algorithms: RSA-2048 + DSA  
Type:       Traditional public-key cryptography
Security:   ❌ NOT Quantum-Safe (vulnerable to quantum computers)
Speed:      ⚡⚡ Fast
When:       Legacy compatibility or performance-critical
```

### **⚡ Hybrid Mode** *(Recommended)*
```
Algorithms: ML-KEM + RSA + ML-DSA + DSA (All combined)
Type:       Both quantum-safe AND classical
Security:   ✅ Maximum Security (secure even if one fails)
Speed:      ⚡ Slower (dual encryption)
When:       Production environments, maximum protection
```

---

## 📊 **What Each Mode Does**

### **When You Switch Modes:**

1. **Immediate Effect:**
   - System configuration updated in database
   - Change logged in audit trail
   - Dashboard shows new mode

2. **For New Messages:**
   - Encrypted using the NEW mode
   - Uses corresponding algorithms
   - Keys generated for new mode if needed

3. **For Existing Messages:**
   - Remain in their ORIGINAL mode
   - Can still be decrypted
   - No re-encryption needed

4. **For New Users:**
   - Keys generated using CURRENT mode
   - Can send/receive in current mode
   - Compatible with all existing users

---

## 🧪 **Testing Workflow**

### **Test 1: Switch to Post-Quantum**
```
1. Select "Post-Quantum" card
2. Reason: "Testing quantum-safe encryption"
3. Click "Switch to PostQuantum"
4. ✅ See: "Now using ML-KEM-768 + ML-DSA"
5. Test encryption to verify
```

### **Test 2: Switch to Classical**
```
1. Select "Classical" card
2. Reason: "Testing traditional RSA/DSA"
3. Click "Switch to Classical"
4. ✅ See: "Now using RSA-2048 + DSA"
5. Test encryption to verify
```

### **Test 3: Switch to Hybrid**
```
1. Select "Hybrid" card
2. Reason: "Maximum security for production"
3. Click "Switch to Hybrid"
4. ✅ See: "Now using PQC + Classical Combined"
5. Test encryption to verify
```

### **Test 4: Verify with Encryption Test**
```
1. Enter test message: "Secret quantum message"
2. Click "Test Encryption"
3. ✅ Verify current mode is correct
4. ✅ Verify algorithms match
5. ✅ Verify quantum-safe status
```

---

## 📈 **Success Indicators**

### **Mode Switch Success:**
```
✅ Large green box appears
✅ Shows previous → current mode
✅ Lists exact algorithms now active
✅ Confirms new messages will use new mode
✅ Message disappears after 5 seconds
✅ Stats refresh automatically
```

### **Encryption Test Success:**
```
✅ Green box shows test results
✅ Current mode displayed
✅ Algorithms listed
✅ Quantum-safe status confirmed
✅ Test message echoed back
```

### **Visual Indicators:**
```
🟢 Green pulsing dot = Quantum-Safe mode active
🟡 Yellow pulsing dot = Classical mode (not quantum-safe)
```

---

## ❌ **Error Handling**

### **If Mode Switch Fails:**
```
❌ Red box appears
❌ Shows error message
❌ Mode remains unchanged
❌ Check backend logs
❌ Verify database is writable
```

### **If Encryption Test Fails:**
```
❌ Red box appears
❌ Backend may be down
❌ Check if port 8081 is accessible
```

---

## 🔍 **Monitoring**

### **What to Watch:**
1. **Current Mode Card**
   - Shows active mode
   - Pulsing indicator
   - Algorithm details

2. **Mode Change History**
   - All past changes
   - Audit trail
   - Timestamp and reason

3. **System Stats**
   - User count
   - Message count
   - Current mode

---

## 📞 **Quick Reference**

| Action | What Happens | Visual Feedback |
|--------|--------------|-----------------|
| **Switch Mode** | Changes crypto for new operations | ✅ Green success box with details |
| **Test Encryption** | Verifies current mode works | ✅ Shows algorithms & security level |
| **View History** | See all mode changes | 📜 Audit trail display |
| **Monitor Status** | Check system health | 📊 Real-time stats |

---

## 🎯 **Best Practices**

1. **Always test after switching**
   - Use the encryption test feature
   - Verify the mode changed
   - Check algorithms are correct

2. **Document changes**
   - Add reason for mode switch
   - Review history regularly
   - Keep audit trail for compliance

3. **Monitor indicators**
   - Watch the pulsing dot (green = quantum-safe)
   - Check algorithm details
   - Verify stats update

4. **Production recommendations**
   - Use Hybrid mode for maximum security
   - Test thoroughly before switching
   - Keep audit logs backed up

---

## ✨ **Summary**

With the new features, you can now:

✅ **See exactly** when mode switches happen  
✅ **Know which algorithms** are active  
✅ **Test encryption** to verify it's working  
✅ **Monitor in real-time** with visual indicators  
✅ **Track all changes** in audit history  

**Your admin dashboard now provides complete visibility and control over the cryptography system!** 🎉🔐

---

**Built with 🦀 Rust | ⚛️ React | 🛡️ Real PQC | 🔐 Admin Controlled**

