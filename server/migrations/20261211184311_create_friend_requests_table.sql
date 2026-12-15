CREATE TABLE friend_requests (
    sender_id   UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    receiver_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status      TEXT        NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending', 'accepted', 'rejected', 'cancelled')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (sender_id, receiver_id),
    CHECK (sender_id <> receiver_id)
);

-- Needed for ON DELETE CASCADE on receiver_id and "all requests I received".
-- (sender_id lookups are already covered by the primary key.)
CREATE INDEX friend_requests_receiver_idx
    ON friend_requests (receiver_id);

-- Hot path: pending incoming requests, newest first.
CREATE INDEX friend_requests_receiver_pending_idx
    ON friend_requests (receiver_id, created_at DESC)
    WHERE status = 'pending';

-- Optional: block A->B and B->A from both being pending at once.
CREATE UNIQUE INDEX friend_requests_pending_pair_uniq
    ON friend_requests (LEAST(sender_id, receiver_id), GREATEST(sender_id, receiver_id))
    WHERE status = 'pending';