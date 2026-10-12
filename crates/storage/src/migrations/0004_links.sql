-- Schema version 4: relations between records (ADR-004). Both ends are record ids (ADR-010); a link belongs to
-- its source record and is listed from the target by the second index. Link events live in `events`.
CREATE TABLE links (
    source_id  TEXT NOT NULL REFERENCES records (id),
    kind       TEXT NOT NULL,
    target_id  TEXT NOT NULL REFERENCES records (id),
    created_at TEXT NOT NULL,
    PRIMARY KEY (source_id, kind, target_id),
    CHECK (source_id <> target_id)
);

CREATE INDEX links_by_target ON links (target_id);
