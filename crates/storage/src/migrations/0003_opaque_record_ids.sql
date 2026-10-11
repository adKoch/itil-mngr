-- Schema version 3: a record gets an opaque UUID id (ADR-010) and keeps its readable key (`CHG-12`, ADR-004).
-- `new_record_id()` is registered by the migrator. Events, in their column and in their serialised payload, move
-- from the key to the id.
CREATE TABLE record_ids AS SELECT id AS key, new_record_id() AS id FROM records;

DROP INDEX events_by_record;
ALTER TABLE records RENAME TO old_records;
ALTER TABLE events RENAME TO old_events;

CREATE TABLE records (
    id          TEXT PRIMARY KEY,
    key         TEXT NOT NULL UNIQUE,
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
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    record_id   TEXT REFERENCES records (id),
    kind        TEXT NOT NULL,
    payload     TEXT NOT NULL,
    happened_at TEXT NOT NULL
);

CREATE INDEX events_by_record ON events (record_id, id);

INSERT INTO records (id, key, type, number, title, description, state, created_at, updated_at, tags, fields)
SELECT ids.id, old.id, old.type, old.number, old.title, old.description, old.state, old.created_at,
       old.updated_at, old.tags, old.fields
FROM old_records AS old JOIN record_ids AS ids ON ids.key = old.id;

-- Trait and type events have no record and stay as they are.
INSERT INTO events (id, record_id, kind, payload, happened_at)
SELECT old.id, ids.id, old.kind,
       CASE
           WHEN old.record_id IS NULL THEN old.payload
           WHEN old.kind = 'created' THEN json_set(old.payload, '$.record.id', ids.id, '$.record.key', ids.key)
           ELSE json_set(old.payload, '$.id', ids.id)
       END,
       old.happened_at
FROM old_events AS old LEFT JOIN record_ids AS ids ON ids.key = old.record_id;

DROP TABLE old_events;
DROP TABLE old_records;
DROP TABLE record_ids;
