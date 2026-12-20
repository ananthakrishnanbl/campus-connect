CREATE TABLE conversations (
    conversation_id BLOB    NOT NULL CHECK (length(conversation_id) = 16),
    user_id         BLOB    NOT NULL CHECK (length(user_id) = 16),
    peer_id         BLOB    NOT NULL CHECK (length(peer_id) = 16),

    last_seq        INTEGER NOT NULL DEFAULT 0 CHECK (last_seq >= 0),
    unread_count    INTEGER NOT NULL DEFAULT 0 CHECK (unread_count >= 0),
    last_message_at TEXT,
    chats_in_cache  INTEGER NOT NULL DEFAULT 0 CHECK (chats_in_cache >= 0),

    PRIMARY KEY (user_id, conversation_id),
    UNIQUE (user_id, peer_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX idx_conversations_recent
    ON conversations (user_id, last_message_at DESC);