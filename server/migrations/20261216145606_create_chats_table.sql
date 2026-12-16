-- Add migration script here
-- up
CREATE TABLE chats (
    id              UUID        PRIMARY KEY,   -- client-generated, stops duplicates
    seq             BIGINT      GENERATED ALWAYS AS IDENTITY,
    conversation_id UUID        NOT NULL,
    sender_id       UUID        NOT NULL,
    body            TEXT        NOT NULL,
    status          TEXT        NOT NULL DEFAULT 'sent',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    delivered_at    TIMESTAMPTZ,
    read_at         TIMESTAMPTZ
);

-- chat history, newest first, per conversation
CREATE INDEX idx_chats_conversation_seq ON chats (conversation_id, seq DESC);

-- down
-- DROP TABLE chats;