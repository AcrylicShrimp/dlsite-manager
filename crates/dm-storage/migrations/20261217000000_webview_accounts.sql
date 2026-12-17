-- Old account UUIDs cannot prove ownership of a Play customer ID. Remove only
-- the account graph, leaving works, tags, downloads and settings intact.
DELETE FROM account_works;
DELETE FROM sync_runs;
DROP TABLE accounts;

CREATE TABLE accounts (
    id TEXT PRIMARY KEY NOT NULL,
    customer_id TEXT NOT NULL UNIQUE CHECK (length(customer_id) > 0),
    label TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    last_login_at TEXT,
    last_sync_at TEXT
);
CREATE INDEX accounts_enabled_idx ON accounts(enabled);
