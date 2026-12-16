CREATE TABLE conversations (
    conversation_id UUID NOT NULL,
    user_id         UUID NOT NULL,
    peer_id         UUID NOT NULL,
    PRIMARY KEY (conversation_id, user_id),
    UNIQUE (user_id, peer_id)
);