-- Add migration script here
CREATE TABLE user_tokens (
    refresh_token TEXT        PRIMARY KEY,          -- SHA-256 hex of the token (never the raw token)
    user_id       UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at    TIMESTAMPTZ NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX user_tokens_user_id_idx ON user_tokens (user_id);
CREATE INDEX user_tokens_expires_at_idx ON user_tokens (expires_at);