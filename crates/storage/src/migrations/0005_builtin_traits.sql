-- Schema version 5: everything 0.2 keeps (REQ-002); later 0.2 tasks add no migration.
-- The built-in values sit in their own indexed columns; none is a value, so records of 0.1 hold none.
ALTER TABLE records ADD COLUMN scope TEXT;
ALTER TABLE records ADD COLUMN assignee TEXT;
ALTER TABLE records ADD COLUMN assignment_group TEXT;
ALTER TABLE records ADD COLUMN due TEXT;

CREATE INDEX records_by_scope ON records (scope);
CREATE INDEX records_by_assignee ON records (assignee);
CREATE INDEX records_by_assignment_group ON records (assignment_group);
CREATE INDEX records_by_due ON records (due);

-- One row per built-in trait, all off, so a 0.1 database behaves as before.
CREATE TABLE builtin_modes (
    builtin TEXT PRIMARY KEY CHECK (builtin IN ('scope', 'assignment', 'due')),
    mode    TEXT NOT NULL DEFAULT 'off' CHECK (mode IN ('off', 'on', 'enforced'))
);
INSERT INTO builtin_modes (builtin) VALUES ('scope'), ('assignment'), ('due');

-- Data the tool manages, stored like traits and types: the key in `name`, the rest as JSON in `definition`.
CREATE TABLE scopes (
    name       TEXT PRIMARY KEY,
    definition TEXT NOT NULL
);
CREATE TABLE users (
    name       TEXT PRIMARY KEY,
    definition TEXT NOT NULL
);
CREATE TABLE groups (
    name       TEXT PRIMARY KEY,
    definition TEXT NOT NULL
);
CREATE TABLE views (
    name       TEXT PRIMARY KEY,
    definition TEXT NOT NULL
);

-- Local settings of the database, one value per name (for example who "me" is).
CREATE TABLE settings (
    name  TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
