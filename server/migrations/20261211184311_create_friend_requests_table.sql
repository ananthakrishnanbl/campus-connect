-- Add migration script here
CREATE TABLE friend_requests (
    sender_id   UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    receiver_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    PRIMARY KEY (sender_id, receiver_id),
    CHECK (sender_id <> receiver_id)
);

CREATE INDEX friend_requests_receiver_idx ON friend_requests (receiver_id);