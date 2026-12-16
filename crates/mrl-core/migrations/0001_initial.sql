-- Migration 0001: local profile, lesson conversation sessions, and ordered turns.
-- Timestamps are UTC RFC 3339 text. Identifiers are UUID v4 text.

CREATE TABLE local_profile (
    id          TEXT PRIMARY KEY NOT NULL,
    created_at  TEXT NOT NULL
);

CREATE TABLE conversation_sessions (
    id              TEXT PRIMARY KEY NOT NULL,
    profile_id      TEXT NOT NULL REFERENCES local_profile(id),
    course_id       TEXT NOT NULL,
    course_version  TEXT NOT NULL,
    lesson_id       TEXT NOT NULL,
    lesson_version  TEXT NOT NULL,
    status          TEXT NOT NULL CHECK (status IN ('active', 'completed', 'archived')),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE INDEX idx_sessions_lookup
    ON conversation_sessions (profile_id, course_id, lesson_id, status, updated_at);

CREATE TABLE conversation_turns (
    id                   TEXT PRIMARY KEY NOT NULL,
    session_id           TEXT NOT NULL REFERENCES conversation_sessions(id),
    seq                  INTEGER NOT NULL CHECK (seq >= 1),
    role                 TEXT NOT NULL CHECK (role IN ('student', 'instructor')),
    content              TEXT NOT NULL,
    status               TEXT NOT NULL CHECK (status IN ('pending', 'failed', 'evaluated', 'delivered')),
    -- Instructor turns: the student turn this feedback addresses.
    responds_to_turn_id  TEXT REFERENCES conversation_turns(id),
    -- 'demo' or 'live'; never stores credentials.
    instructor_mode      TEXT CHECK (instructor_mode IN ('demo', 'live')),
    provider             TEXT,
    model                TEXT,
    -- Scope gating (architecture §5A).
    scope_category       TEXT CHECK (scope_category IN ('in_scope', 'adjacent', 'off_topic', 'prohibited')),
    gating_outcome       TEXT CHECK (gating_outcome IN ('answered', 'redirected', 'declined', 'blocked')),
    failure_reason       TEXT,
    attempt_count        INTEGER NOT NULL DEFAULT 0,
    -- Structured learning evidence kept separate from learner-facing prose.
    feedback_json        TEXT,
    created_at           TEXT NOT NULL,
    updated_at           TEXT NOT NULL,
    UNIQUE (session_id, seq),
    CHECK ((role = 'student' AND status IN ('pending', 'failed', 'evaluated'))
        OR (role = 'instructor' AND status = 'delivered' AND responds_to_turn_id IS NOT NULL AND instructor_mode IS NOT NULL))
);

-- At most one instructor feedback turn per student turn.
CREATE UNIQUE INDEX idx_turns_one_feedback_per_student
    ON conversation_turns (responds_to_turn_id) WHERE responds_to_turn_id IS NOT NULL;
