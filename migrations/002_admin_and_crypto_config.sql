-- Add role to users table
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
INSERT INTO system_config (config_key, config_value, updated_at)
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

-- Insert default admin user (password: admin123)
-- Password hash for "admin123" using argon2
INSERT INTO users (id, username, email, password_hash, role, created_at)
VALUES (
    'admin-' || lower(hex(randomblob(16))),
    'admin',
    'admin@qumail.local',
    '$argon2id$v=19$m=19456,t=2,p=1$aGFzaHNhbHRzYWx0$8K0VaXlvHkYV7pZvV5gv4w',
    'admin',
    datetime('now')
) ON CONFLICT(email) DO NOTHING;

