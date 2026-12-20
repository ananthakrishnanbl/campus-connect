-- Add migration script here
CREATE TABLE chats (
    id              BLOB    NOT NULL PRIMARY KEY CHECK (length(id) = 16),
    conversation_id BLOB    NOT NULL CHECK (length(conversation_id) = 16),
    seq             INTEGER,
    body            TEXT    NOT NULL,
    sender_id       BLOB NOT NULL CHECK (length(sender_id) = 16),
    status          TEXT    NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending', 'sent', 'delivered', 'read', 'failed')),
    created_at      TEXT,
    delivered_at    TEXT,
    read_at         TEXT
);

CREATE INDEX idx_chats_conversation_seq ON chats (conversation_id, seq DESC);