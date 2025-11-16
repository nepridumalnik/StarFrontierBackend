-- ================================================
-- Star Frontier – Minimal DB Init
-- Users, Worlds, User Positions
-- ================================================

SET client_encoding = 'UTF8';

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- ================================================
-- USERS
-- ================================================

CREATE TABLE IF NOT EXISTS users (
    id           BIGSERIAL PRIMARY KEY,
    username     VARCHAR(64) UNIQUE NOT NULL,
    display_name VARCHAR(128),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);

-- ================================================
-- WORLDS
-- ================================================

CREATE TABLE IF NOT EXISTS worlds (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name       VARCHAR(128) NOT NULL,
    seed       BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_worlds_seed ON worlds(seed);

-- ================================================
-- USER POSITIONS
-- ================================================

CREATE TABLE IF NOT EXISTS user_positions (
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    world_id UUID NOT NULL REFERENCES worlds(id) ON DELETE CASCADE,

    pos_x DOUBLE PRECISION NOT NULL,
    pos_y DOUBLE PRECISION NOT NULL,

    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (user_id)
);

-- ================================================
-- INITIAL DATA
-- ================================================

-- Create test world
INSERT INTO worlds (name, seed)
VALUES ('Test World', 111222333)
ON CONFLICT DO NOTHING;

-- Create test user
INSERT INTO users (username, display_name)
VALUES ('test_user', 'Test User')
ON CONFLICT DO NOTHING;

-- Set initial test user position
INSERT INTO user_positions (user_id, world_id, pos_x, pos_y)
SELECT u.id, w.id, 0.0, 0.0
FROM users u, worlds w
WHERE u.username = 'test_user'
  AND w.name = 'Test World'
ON CONFLICT DO NOTHING;
