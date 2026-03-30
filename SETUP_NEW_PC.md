# 🖥️ Setting Up QuMail on a New PC

## Prerequisites

1. **Rust** - Install from https://rustup.rs/
2. **Node.js 20+** - Install from https://nodejs.org/
3. **Git** (if cloning from GitHub)

---

## Step 1: Download/Clone the Project

```cmd
git clone <your-github-repo-url>
cd PQC
```

Or extract the downloaded ZIP file.

---

## Step 2: Build the Backend

**IMPORTANT:** You MUST build the backend on the new PC!

```cmd
cd E:\PQC
cargo build --release
```

This will take 5-10 minutes the first time. Wait for it to finish!

---

## Step 3: Install Frontend Dependencies

```cmd
cd E:\PQC\frontend
npm install
```

---

## Step 4: Start the Services

### Option A: Use the Batch File (Easiest)

```cmd
cd E:\PQC
START_QUMAIL.bat
```

### Option B: Manual Start

**Terminal 1 - Backend:**
```cmd
cd E:\PQC
set DATABASE_URL=sqlite://E:\PQC\qumail.db
set PORT=8081
set HOST=0.0.0.0
target\release\qumail.exe
```

**Terminal 2 - Frontend:**
```cmd
cd E:\PQC\frontend
npm run dev
```

---

## Step 5: Check if Backend is Running

### Method 1: Check Port
```cmd
netstat -an | findstr ":8081"
```

You should see `LISTENING` status.

### Method 2: Test API
Open browser or use curl:
```
http://localhost:8081/api/health
```

Should return: `{"status":"ok"}`

### Method 3: Check Backend Window
Look for a CMD window titled "QuMail Backend" - it should show:
```
🚀 Starting QuMail - Quantum-Safe Messaging Platform
📍 Server binding to 0.0.0.0:8081
✅ Database connection established
```

---

## Step 6: Access from Another PC on Network

### On the Server PC (where backend runs):

1. **Find your IP address:**
```cmd
ipconfig
```
Look for "IPv4 Address" (e.g., `192.168.1.100`)

2. **Allow firewall access:**
```cmd
netsh advfirewall firewall add rule name="QuMail Backend" dir=in action=allow protocol=TCP localport=8081
netsh advfirewall firewall add rule name="QuMail Frontend" dir=in action=allow protocol=TCP localport=5173
```

### On the Client PC (other computer):

1. **Open browser and go to:**
```
http://<SERVER_IP>:5173
```
Example: `http://192.168.1.100:5173`

2. **If registration fails, check:**
   - Backend is running on server PC
   - Firewall allows connections
   - Both PCs are on same network
   - Try accessing backend directly: `http://<SERVER_IP>:8081/api/health`

---

## Troubleshooting

### "Backend not running"
- Check if `target\release\qumail.exe` exists
- If not, run `cargo build --release`
- Check backend CMD window for errors

### "Network error" when registering
- Backend must be running
- Check firewall settings
- Verify backend is accessible: `http://<SERVER_IP>:8081/api/health`
- Check CORS settings in `src/main.rs`

### "Cannot find qumail.exe"
- You need to build first: `cargo build --release`
- This creates `target\release\qumail.exe`

### "Port already in use"
- Another program is using port 8081 or 5173
- Close other applications
- Or change ports in `.env` file

---

## Quick Checklist

- [ ] Rust installed (`cargo --version`)
- [ ] Node.js installed (`node --version`)
- [ ] Backend built (`target\release\qumail.exe` exists)
- [ ] Frontend dependencies installed (`frontend\node_modules` exists)
- [ ] Backend running (check port 8081)
- [ ] Frontend running (check port 5173)
- [ ] Firewall allows connections
- [ ] Backend accessible: `http://localhost:8081/api/health`

---

## Testing Backend is Working

```cmd
curl http://localhost:8081/api/health
```

Or open in browser: `http://localhost:8081/api/health`

Should return: `{"status":"ok"}`


