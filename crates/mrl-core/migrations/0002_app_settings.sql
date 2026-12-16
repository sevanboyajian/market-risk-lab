-- Non-secret application settings (for example the AI gateway URL and the
-- chosen instructor mode). Secrets such as the gateway installation token are
-- never stored here; they live in the OS credential store.
CREATE TABLE app_settings (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
