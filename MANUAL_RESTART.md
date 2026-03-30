# 🔧 Manual Restart Instructions

## ⚠️ IMPORTANT: Close Old Windows First!

### **Step 1: Close Both Running Windows**
You should have 2 CMD windows open:
- **"QuMail Backend"** window
- **"QuMail Frontend"** window

**→ Close BOTH windows (click X or Ctrl+C)**

---

## 🚀 Step 2: Start Fresh

### **A. Start Backend** (in new terminal):

```cmd
cd E:\PQC
set DATABASE_URL=sqlite://E:\PQC\qumail.db
set PORT=8081
cargo build --release
target\release\qumail.exe
```

**Wait for:** `Server binding to 127.0.0.1:8081`

---

### **B. Start Frontend** (in another new terminal):

```cmd
cd E:\PQC\frontend
npm run dev
```

**Wait for:** `Local: http://localhost:5173`

---

## 🎯 Step 3: Test the Chat

### **1. Open Browser:**
```
http://localhost:5173
```

### **2. Login with one of your users:**
Example: `alice@test.com` / `password123`

### **3. You Should See:**

```
┌─────────────────────────────────────┐
│  QuMail     alice    Logout         │
├─────────────┬───────────────────────┤
│ Users (2)   │                       │
│             │  Select a user →      │
│ Alice       │                       │
│ (You)       │                       │
│             │                       │
│ Bob         │                       │
│ bob@test.com│                       │
│ [Click me!] │                       │
└─────────────┴───────────────────────┘
```

### **4. Click "Bob" to start chatting!**

---

## 📊 Verify Users Endpoint:

Test in your browser or terminal:
```
http://localhost:8081/api/users
```

Should return:
```json
[
  {
    "id": "...",
    "username": "alice",
    "email": "alice@test.com",
    "created_at": "..."
  },
  {
    "id": "...",
    "username": "bob", 
    "email": "bob@test.com",
    "created_at": "..."
  }
]
```

---

## ✅ Features You'll Get:

1. **User List** - All registered users in sidebar
2. **Click to Chat** - Select any user to message
3. **PQC Encryption** - ML-KEM-768 + ML-DSA-65
4. **Time-Lock** - Optional delayed decryption
5. **Real-time Updates** - Messages appear instantly
6. **Success Feedback** - Know when messages sent
7. **Logout** - Secure session management

---

## 🔐 Message Flow:

```
You type message
    ↓
Frontend sends to backend
    ↓
Backend encrypts with ML-KEM-768
    ↓
Backend signs with ML-DSA-65
    ↓
Saves to database (qumail.db)
    ↓
Returns success
    ↓
Message appears in your chat!
```

---

**Need help? Just ask!** 🚀










