# QuMail - Quick Start Guide

## 🚀 Get Started in 5 Minutes

### Option 1: Docker (Recommended)

**Prerequisites:**
- Docker and Docker Compose installed

**Steps:**

```bash
# 1. Clone the repository
cd E:\PQC

# 2. Start all services
docker-compose up -d

# 3. Wait for services to be ready (30-60 seconds)
docker-compose logs -f backend

# 4. Access the application
# Frontend: http://localhost:3000
# Backend API: http://localhost:8080
# API Health: http://localhost:8080/api/health
```

That's it! The application is now running with:
- ✅ PostgreSQL database
- ✅ Redis cache
- ✅ Rust backend with PQC
- ✅ React frontend

---

### Option 2: Local Development

**Prerequisites:**
- Rust (latest stable)
- Node.js 20+
- PostgreSQL 16+
- Redis 7+
- liboqs (Post-Quantum Crypto library)

**1. Install liboqs:**

```bash
# Linux/macOS
git clone https://github.com/open-quantum-safe/liboqs.git
cd liboqs
mkdir build && cd build
cmake -DCMAKE_INSTALL_PREFIX=/usr/local ..
make -j$(nproc)
sudo make install
sudo ldconfig  # Linux only
```

**2. Setup Database:**

```bash
# Start PostgreSQL
sudo systemctl start postgresql  # Linux
# or
brew services start postgresql@16  # macOS

# Create database
createdb qumail

# Run migrations
psql qumail < migrations/001_init.sql
```

**3. Start Backend:**

```bash
# Copy environment variables
cp env.example .env

# Edit .env with your settings
nano .env

# Run backend
cargo run --release
```

**4. Start Frontend:**

```bash
cd frontend

# Install dependencies
npm install

# Start dev server
npm run dev
```

**5. Access:**
- Frontend: http://localhost:5173
- Backend: http://localhost:8080

---

## 📖 Usage Guide

### 1. Register an Account

Navigate to http://localhost:3000/register

- Your **ML-KEM** and **ML-DSA** keypairs will be automatically generated
- Hybrid mode is enabled by default (PQC + Classical)

### 2. Send a Message

1. Go to Messages page
2. Enter recipient email
3. Type your message
4. (Optional) Enable time-lock for future delivery
5. Click "Send Encrypted Message"

**What happens behind the scenes:**
```
1. ML-KEM encapsulation → shared secret
2. AES-256-GCM encryption → ciphertext
3. ML-DSA signature → authenticity
4. Classical ECDH/ECDSA → fallback protection
```

### 3. View Security Status

Go to Dashboard or Security page to see:

- **Security Monitor**: Real-time status of PQC + Classical layers
- **Quantum Threat Dashboard**: Track quantum computing progress
- **Key Management**: View and rotate your cryptographic keys

---

## 🔍 API Endpoints

### Health Check
```bash
curl http://localhost:8080/api/health
```

### Register User
```bash
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "username": "alice",
    "email": "alice@example.com",
    "password": "secure-password"
  }'
```

### Login
```bash
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "alice@example.com",
    "password": "secure-password"
  }'
```

### Security Status
```bash
curl http://localhost:8080/api/security/status
```

---

## 🧪 Testing

### Backend Tests
```bash
cargo test
```

### Frontend Tests
```bash
cd frontend
npm test
```

### Integration Tests
```bash
# Start services
docker-compose up -d

# Run tests
cargo test --test integration_tests
```

---

## 🐛 Troubleshooting

### "liboqs not found" Error

**Solution:**
```bash
# Ensure liboqs is installed
export LD_LIBRARY_PATH=/usr/local/lib:$LD_LIBRARY_PATH
sudo ldconfig
```

### Database Connection Failed

**Solution:**
```bash
# Check PostgreSQL is running
sudo systemctl status postgresql

# Check connection string in .env
DATABASE_URL=postgresql://qumail:qumail@localhost:5432/qumail
```

### Frontend Can't Connect to Backend

**Solution:**
```bash
# Check backend is running
curl http://localhost:8080/api/health

# Check CORS settings in src/main.rs
# Check proxy settings in frontend/vite.config.ts
```

---

## 📚 Next Steps

1. **Read the docs**: See [README.md](README.md) for detailed architecture
2. **Explore the code**: Start with `src/crypto/` for PQC implementations
3. **Customize**: Modify security parameters in `src/config.rs`
4. **Deploy**: Use Docker Compose for production deployment

---

## 🆘 Need Help?

- 📖 Documentation: [README.md](README.md)
- 🐛 Issues: Report bugs on GitHub
- 💬 Questions: Open a discussion

---

**Built with 🦀 Rust and ⚛️ React | Quantum-Safe Since 2025**










