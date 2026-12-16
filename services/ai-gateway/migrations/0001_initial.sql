-- Gateway records hold pseudonymous installation identifiers, categories,
-- counts, and timestamps only. Never store student narrative text here.

CREATE TABLE installations (
    install_id  TEXT PRIMARY KEY,
    -- SHA-256 (hex) of the installation token; the token itself is never stored.
    token_hash  TEXT NOT NULL UNIQUE,
    label       TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'active'
                CHECK (status IN ('active', 'suspended', 'revoked')),
    created_at  TEXT NOT NULL
);

-- One row per installation per UTC hour (hour = 'YYYY-MM-DDTHH').
CREATE TABLE usage_hourly (
    install_id       TEXT NOT NULL REFERENCES installations(install_id),
    hour             TEXT NOT NULL,
    requests         INTEGER NOT NULL DEFAULT 0,
    in_scope         INTEGER NOT NULL DEFAULT 0,
    adjacent         INTEGER NOT NULL DEFAULT 0,
    off_topic        INTEGER NOT NULL DEFAULT 0,
    prohibited       INTEGER NOT NULL DEFAULT 0,
    injection_flags  INTEGER NOT NULL DEFAULT 0,
    blocked_outputs  INTEGER NOT NULL DEFAULT 0,
    provider_errors  INTEGER NOT NULL DEFAULT 0,
    input_tokens     INTEGER NOT NULL DEFAULT 0,
    output_tokens    INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (install_id, hour)
);

CREATE INDEX usage_hourly_hour ON usage_hourly(hour);
