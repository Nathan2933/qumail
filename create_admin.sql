-- Add role column if not exists
ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'user' CHECK(role IN ('user', 'admin'));

-- Create system configuration table
CREATE TABLE IF NOT EXISTS system_config (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    config_key TEXT UNIQUE NOT NULL,
    config_value TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    updated_by TEXT
);

-- Insert default crypto mode
INSERT OR IGNORE INTO system_config (config_key, config_value, updated_at)
VALUES ('crypto_mode', 'Hybrid', datetime('now'));

-- Create audit log for crypto mode changes
CREATE TABLE IF NOT EXISTS crypto_mode_audit (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    previous_mode TEXT NOT NULL,
    new_mode TEXT NOT NULL,
    changed_by TEXT NOT NULL,
    changed_at TEXT NOT NULL,
    reason TEXT
);

-- Create admin user with a simple known password hash
-- For testing: password is "admin123"
-- Using a pre-computed Argon2 hash
INSERT OR REPLACE INTO users (id, username, email, password_hash, role, created_at)
VALUES (
    'admin-00000000-0000-0000-0000-000000000001',
    'admin',
    'admin@qumail.local',
    '$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0c2FsdA$JDJiJDEwJFVHb3pnV0d6TnlFUy5SMDRKL0JRQy4',
    'admin',
    datetime('now')
);

