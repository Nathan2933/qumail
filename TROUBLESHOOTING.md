# 🔧 Troubleshooting QuMail

## Problem: Registration Fails / Network Error

### Step 1: Check if Backend is Built

**On the new PC, you MUST build the backend first!**

```cmd
cd E:\PQC
cargo build --release
```

**Check if built:**
```cmd
dir target\release\qumail.exe
```

If file doesn't exist → **You need to build it!**

---

### Step 2: Check if Backend is Running

**Quick Check:**
```cmd
CHECK_BACKEND.bat
```

**Manual Check:**
```cmd
netstat -an | findstr ":8081"
```

Look for `LISTENING` status.

**Test API:**
Open browser: `http://localhost:8081/api/health`

Should show: `{"status":"ok"}`

---

### Step 3: Start Backend if Not Running

**Option A - Batch File:**
```cmd
START_QUMAIL.bat
```

**Option B - Manual:**
```cmd
cd E:\PQC
set DATABASE_URL=sqlite://E:\PQC\qumail.db
set PORT=8081
set HOST=0.0.0.0
target\release\qumail.exe
```

**Look for these messages in the backend window:**
```
🚀 Starting QuMail - Quantum-Safe Messaging Platform
📍 Server binding to 0.0.0.0:8081
✅ Database connection established
✅ ML-KEM and ML-DSA ready
```

---

### Step 4: Check Frontend is Running

```cmd
netstat -an | findstr ":5173"
```

Should show `LISTENING`.

**Start frontend if needed:**
```cmd
cd E:\PQC\frontend
npm run dev
```

---

### Step 5: Access from Another PC

**On Server PC (where backend runs):**

1. **Find your IP:**
```cmd
ipconfig
```
Look for IPv4 Address (e.g., `192.168.1.100`)

2. **Allow firewall:**
```cmd
netsh advfirewall firewall add rule name="QuMail Backend" dir=in action=allow protocol=TCP localport=8081
netsh advfirewall firewall add rule name="QuMail Frontend" dir=in action=allow protocol=TCP localport=5173
```

**On Client PC (other computer):**

1. Open browser: `http://<SERVER_IP>:5173`
   Example: `http://192.168.1.100:5173`

2. **If registration still fails:**
   - Check backend is accessible: `http://<SERVER_IP>:8081/api/health`
   - Check both PCs on same network
   - Check firewall on server PC

---

## Common Errors

### "Cannot find qumail.exe"
**Solution:** Build the backend
```cmd
cargo build --release
```

### "Port 8081 already in use"
**Solution:** Another program is using the port
```cmd
netstat -ano | findstr ":8081"
```
Kill the process or change port in START_QUMAIL.bat

### "Network error" when registering
**Check:**
1. Backend is running (Step 2)
2. Backend is accessible: `http://localhost:8081/api/health`
3. Frontend is running
4. If from another PC: Use server IP, not localhost

### "Connection refused"
**Solution:** 
- Backend not running → Start it
- Wrong IP address → Use server's IP
- Firewall blocking → Allow ports 8081 and 5173

---

## Quick Diagnostic Commands

```cmd
REM Check if backend built
dir target\release\qumail.exe

REM Check if backend running
netstat -an | findstr ":8081"

REM Test backend API
curl http://localhost:8081/api/health

REM Check frontend running
netstat -an | findstr ":5173"

REM Find your IP address
ipconfig | findstr IPv4
```

---

## Complete Setup Checklist for New PC

- [ ] Install Rust: `rustup.rs`
- [ ] Install Node.js 20+: `nodejs.org`
- [ ] Clone/download project from GitHub
- [ ] Build backend: `cargo build --release` (5-10 min)
- [ ] Install frontend: `cd frontend && npm install`
- [ ] Start backend: `START_QUMAIL.bat` or manual
- [ ] Verify backend: `http://localhost:8081/api/health`
- [ ] Verify frontend: `http://localhost:5173`
- [ ] If network access: Configure firewall
- [ ] If network access: Use server IP, not localhost

---

## Still Having Issues?

1. **Check backend window** - Look for error messages
2. **Check frontend console** - Press F12 in browser, check Console tab
3. **Check network tab** - Press F12, Network tab, see what requests fail
4. **Verify database** - Make sure `qumail.db` file exists in project root


