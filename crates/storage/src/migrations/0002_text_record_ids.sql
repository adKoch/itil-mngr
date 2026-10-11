-- Schema version 2: a record's id is the text key the kernel gives it (ADR-004), and the event log also holds
-- changes that belong to no record (traits and types, ADR-006). Nothing wrote to these tables before.
DROP TABLE events;
DROP TABLE records;

CREATE TABLE records (
    id          TEXT PRIMARY KEY,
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

-- Append-only; `payload` is the serialised event. `record_id` is NULL for trait and type changes.
CREATE TABLE events (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    record_id   TEXT REFERENCES records (id),
    kind        TEXT NOT NULL,
    payload     TEXT NOT NULL,
    happened_at TEXT NOT NULL
);

CREATE INDEX events_by_record ON events (record_id, id);
