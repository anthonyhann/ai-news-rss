CREATE TABLE IF NOT EXISTS deals (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    offer_type TEXT NOT NULL,
    status TEXT NOT NULL,
    official_url TEXT NOT NULL,
    expires_at TEXT,
    verified_at TEXT,
    first_seen_at TEXT NOT NULL,
    last_seen_at TEXT NOT NULL,
    priority INTEGER NOT NULL DEFAULT 0,
    payload_json TEXT NOT NULL,
    verification_error TEXT
);

CREATE INDEX IF NOT EXISTS idx_deals_status ON deals(status, priority DESC, last_seen_at DESC);
CREATE INDEX IF NOT EXISTS idx_deals_verified_at ON deals(verified_at);

CREATE TABLE IF NOT EXISTS deal_refresh (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    refreshed_at TEXT NOT NULL
);
