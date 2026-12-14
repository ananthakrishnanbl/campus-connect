CREATE TABLE friend_requests (
    sender_id   UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    receiver_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status      TEXT NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending','accepted','rejected','cancelled')),

    PRIMARY KEY (sender_id, receiver_id),
    CHECK (sender_id <> receiver_id)
);

-- "Requests I received" + cascade on receiver_id
CREATE INDEX friend_requests_receiver_idx ON friend_requests (receiver_id);

-- Hot path: pending incoming only
CREATE INDEX friend_requests_receiver_pending_idx
    ON friend_requests (receiver_id) WHERE status = 'pending';