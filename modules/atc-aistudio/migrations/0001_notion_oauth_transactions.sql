-- ATC-AI-Studio: one-time Notion OAuth state transactions.
-- Apply before deploying the Notion OAuth callback implementation.
CREATE TABLE IF NOT EXISTS notion_oauth_transactions (
  state_hash TEXT PRIMARY KEY,
  uid TEXT NOT NULL,
  session_hash TEXT NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS notion_oauth_transactions_expires_at_idx
  ON notion_oauth_transactions (expires_at);
