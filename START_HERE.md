# Quick start — QuMail

## Full app (backend + UI)

1. Build the backend once: `cargo build --release` (needs Rust toolchain).
2. Double-click **`START_QUMAIL.bat`** (starts API on port **8081** and Vite on **5173**).
3. Open **http://localhost:5173** (this PC) or **http://&lt;this-PC-LAN-IP&gt;:5173** (other devices on the same network).

## Frontend only (UI preview, no login/API)

```bash
cd frontend
npm install
npm run dev
```

Then open **http://localhost:5173**. Registration and chat need the Rust backend running.

## Docker (production-style)

```bash
docker compose -f docker-compose.prod.yml up --build -d
```

Open **http://localhost:8080** (or set `WEB_PORT` in `.env`). Set **`JWT_SECRET`** before real users.

See **`RUNNING.md`** and **`QUICKSTART.md`** for more detail.
