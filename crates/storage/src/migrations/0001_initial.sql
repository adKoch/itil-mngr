-- Schema version 1: the tables later tasks fill (ADR-009). Trait fields live as JSON next to the record (ADR-005).
CREATE TABLE types (
    name       TEXT PRIMARY KEY,
    definition TEXT NOT NULL
);

CREATE TABLE traits (
    name       TEXT PRIMARY KEY,
    definition TEXT NOT NULL
);

CREATE TABLE records (
    id          INTEGER PRIMARY KEY,
    type        TEXT    NOT NULL,
    number      INTEGER NOT NULL,
    title       TEXT    NOT NULL,
    description TEXT    NOT NULL DEFAULT '',
    state       TEXT    NOT NULL,
    created_at  TEXT    NOT NULL,
    updated_at  TEXT    NOT NULL,
    tags        TEXT    NOT NULL DEFAULT '[]',
    fields      TEXT    NOT NULL DEFAULT '{}',
    UNIQUE (type, number)
);

CREATE TABLE events (
    id          INTEGER PRIMARY KEY,
    record_id   INTEGER NOT NULL REFERENCES records (id),
    kind        TEXT    NOT NULL,
    payload     TEXT    NOT NULL DEFAULT '{}',
    happened_at TEXT    NOT NULL
);

-- The last number handed out per type (ADR-004); kept apart from records so a number is never reused.
CREATE TABLE type_counters (
    type        TEXT PRIMARY KEY,
    last_number INTEGER NOT NULL
);
