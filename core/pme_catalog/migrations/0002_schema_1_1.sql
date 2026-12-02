-- Catalog schema 1.1 (additive MINOR change, task 25.H). Applied on top of 1.0 inside one
-- transaction. Rules and rationale: docs/12-roadmap/catalog-schema-v1.md and import-pipeline-v1.md.

-- Where a revision was discovered. One row per imported file. Append-only (domain model: Media_Source).
CREATE TABLE media_source (
    source_id       INTEGER PRIMARY KEY AUTOINCREMENT,
    revision_id     TEXT NOT NULL,
    component_id    INTEGER NOT NULL,
    source_kind     TEXT NOT NULL CHECK (source_kind IN ('folder-import')),
    source_path     TEXT NOT NULL,
    -- Lower-cased path used to compare, because NTFS paths are case-insensitive.
    source_key      TEXT NOT NULL,
    content_hash    TEXT NOT NULL REFERENCES stored_object (content_hash),
    source_size     INTEGER NOT NULL CHECK (source_size >= 0),
    source_mtime_ns INTEGER NOT NULL,
    discovered_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (revision_id, component_id) REFERENCES media_component (revision_id, component_id),
    UNIQUE (source_key, content_hash)
) STRICT;
CREATE INDEX media_source_by_key ON media_source (source_key, source_size, source_mtime_ns);
CREATE TRIGGER media_source_no_update BEFORE UPDATE ON media_source
BEGIN SELECT RAISE(ABORT, 'media_source is append-only'); END;
CREATE TRIGGER media_source_no_delete BEFORE DELETE ON media_source
BEGIN SELECT RAISE(ABORT, 'media_source is append-only'); END;

-- Append-only audit log. Each event carries the hash of the previous event and its own hash, so an
-- edit, deletion or reordering that does not recompute the chain is detected. Not tamper-proof.
CREATE TABLE audit_event (
    seq       INTEGER PRIMARY KEY AUTOINCREMENT,
    at        TEXT NOT NULL,
    kind      TEXT NOT NULL CHECK (length(kind) > 0),
    subject   TEXT NOT NULL,
    detail    TEXT NOT NULL,
    prev_hash TEXT NOT NULL CHECK (length(prev_hash) = 64),
    hash      TEXT NOT NULL UNIQUE CHECK (length(hash) = 64)
) STRICT;
CREATE TRIGGER audit_event_no_update BEFORE UPDATE ON audit_event
BEGIN SELECT RAISE(ABORT, 'audit_event is append-only'); END;
CREATE TRIGGER audit_event_no_delete BEFORE DELETE ON audit_event
BEGIN SELECT RAISE(ABORT, 'audit_event is append-only'); END;

-- Extracted metadata, kept apart from the Original's records (ADR-008 item 4). It may be
-- re-extracted later, so it can be updated; the Original and its hash never change.
CREATE TABLE revision_metadata (
    revision_id  TEXT NOT NULL PRIMARY KEY REFERENCES media_revision (revision_id),
    status       TEXT NOT NULL
        CHECK (status IN ('extracted', 'file-time-only', 'unparseable', 'unsupported')),
    reason       TEXT,
    extractor    TEXT NOT NULL,
    duration_ms  INTEGER CHECK (duration_ms IS NULL OR duration_ms >= 0),
    width        INTEGER CHECK (width IS NULL OR width > 0),
    height       INTEGER CHECK (height IS NULL OR height > 0),
    extracted_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
CREATE TRIGGER revision_metadata_no_delete BEFORE DELETE ON revision_metadata
BEGIN SELECT RAISE(ABORT, 'revision_metadata cannot be deleted'); END;
