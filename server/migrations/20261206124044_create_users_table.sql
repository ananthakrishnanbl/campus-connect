-- Add migration script here
CREATE TABLE users (
    id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    username    TEXT        NOT NULL,
    name        TEXT        NOT NULL,
    email       TEXT        NOT NULL,
    password    TEXT        NOT NULL, 
    bio         TEXT,
    profile_pic TEXT,
    gender      TEXT,

    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT users_username_key UNIQUE (username),
    CONSTRAINT users_username_len CHECK (char_length(username) BETWEEN 3 AND 30),
    CONSTRAINT users_bio_len      CHECK (bio IS NULL OR char_length(bio) <= 300)
);

CREATE UNIQUE INDEX users_email_key ON users (lower(email));