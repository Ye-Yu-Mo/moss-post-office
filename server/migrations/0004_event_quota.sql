-- Telemetry is write-only and unused by the current client, but the endpoint
-- must still be bounded: a session could otherwise append unbounded rows.
CREATE TABLE IF NOT EXISTS event_usage (
    user_id TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    day     BIGINT NOT NULL,
    bytes   BIGINT NOT NULL,
    PRIMARY KEY (user_id, day)
);

CREATE INDEX IF NOT EXISTS idx_events_created ON events (created_at);
