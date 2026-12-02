-- Catalog schema 1.0 (Phase 01). The schema is the contract; this file is plain SQL so it does not
-- depend on Rust. Rules and rationale: docs/12-roadmap/catalog-schema-v1.md.
-- Executed once, inside one transaction, on an empty database.

CREATE TABLE meta (
    k TEXT NOT NULL PRIMARY KEY,
    v TEXT NOT NULL
) STRICT;

-- Immutable bytes identified by content hash (SHA-256, 64 lowercase hex characters).
CREATE TABLE stored_object (
    content_hash TEXT NOT NULL PRIMARY KEY
        CHECK (length(content_hash) = 64 AND content_hash NOT GLOB '*[^0-9a-f]*'),
    size         INTEGER NOT NULL CHECK (size >= 0),
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- Logical identity of one captured item. Never keyed or merged by content hash (INV-012).
-- protection_tier is NOT NULL: a committed asset always has a tier (INV-016).
CREATE TABLE media_asset (
    asset_id        TEXT NOT NULL PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    lifecycle_state TEXT NOT NULL
        CHECK (lifecycle_state IN ('Ingesting', 'Active', 'Trashed', 'Quarantined', 'Purged')),
    privacy_class   TEXT NOT NULL DEFAULT 'Normal'
        CHECK (privacy_class IN ('Normal', 'Hidden', 'Vault')),
    protection_tier TEXT NOT NULL
        CHECK (protection_tier IN ('Standard', 'Important', 'Critical')),
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

-- One content version of an asset. Revision 1 is the Original. The CHECK (is_original = 0 OR\n-- revision_number = 1) plus UNIQUE (asset_id, revision_number) allow at most one Original per asset.
CREATE TABLE media_revision (
    revision_id         TEXT NOT NULL PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    asset_id            TEXT NOT NULL REFERENCES media_asset (asset_id),
    revision_number     INTEGER NOT NULL CHECK (revision_number >= 1),
    is_original         INTEGER NOT NULL CHECK (is_original IN (0, 1)),
    provenance_status   TEXT NOT NULL
        CHECK (provenance_status IN ('camera-original', 'edited-or-exported-source', 'unknown')),
    captured_at         TEXT,
    captured_at_source  TEXT CHECK (captured_at_source IN ('container', 'exif', 'file-time')),
    created_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((captured_at IS NULL) = (captured_at_source IS NULL)),
    CHECK (is_original = 0 OR revision_number = 1),
    UNIQUE (asset_id, revision_number)
) STRICT;

-- A member file of one revision. File names are display data, never identity.
CREATE TABLE media_component (
    revision_id   TEXT NOT NULL REFERENCES media_revision (revision_id),
    component_id  INTEGER NOT NULL CHECK (component_id >= 1),
    role          TEXT NOT NULL CHECK (role IN ('still', 'motion', 'sidecar', 'raw', 'jpeg', 'video')),
    content_hash  TEXT NOT NULL REFERENCES stored_object (content_hash),
    original_name TEXT NOT NULL,
    PRIMARY KEY (revision_id, component_id)
) STRICT;
CREATE INDEX component_by_hash ON media_component (content_hash);

-- One copy of a Stored_Object at one location. Identity is (content_hash, location_ref).
CREATE TABLE replica (
    content_hash     TEXT NOT NULL REFERENCES stored_object (content_hash),
    location_ref     TEXT NOT NULL CHECK (length(location_ref) > 0),
    state            TEXT NOT NULL CHECK (state IN
        ('MISSING', 'PENDING', 'TRANSFERRING', 'VERIFYING', 'HEALTHY',
         'STALE', 'SUSPECT', 'CORRUPTED', 'REPAIRING')),
    last_verified_at TEXT,
    PRIMARY KEY (content_hash, location_ref)
) STRICT;

-- Allowed Replica transitions (replication-integrity-health.md section 3).
CREATE TABLE replica_transition (
    from_state TEXT NOT NULL,
    to_state   TEXT NOT NULL,
    PRIMARY KEY (from_state, to_state)
) STRICT;
INSERT INTO replica_transition (from_state, to_state) VALUES
    ('MISSING', 'PENDING'),
    ('PENDING', 'TRANSFERRING'),
    ('TRANSFERRING', 'VERIFYING'),
    ('VERIFYING', 'HEALTHY'),
    ('VERIFYING', 'MISSING'),
    ('HEALTHY', 'STALE'),
    ('HEALTHY', 'SUSPECT'),
    ('SUSPECT', 'CORRUPTED'),
    ('SUSPECT', 'HEALTHY'),
    ('CORRUPTED', 'REPAIRING'),
    ('REPAIRING', 'HEALTHY'),
    ('STALE', 'TRANSFERRING');

-- Defence in depth (INV-001, ADR-008): Originals and their records cannot be changed or removed
-- through any SQL path. Phase 01 has no purge path; purge belongs to a later phase.
CREATE TRIGGER stored_object_no_update BEFORE UPDATE ON stored_object
BEGIN SELECT RAISE(ABORT, 'stored_object is immutable'); END;
CREATE TRIGGER stored_object_no_delete BEFORE DELETE ON stored_object
BEGIN SELECT RAISE(ABORT, 'stored_object cannot be deleted'); END;
CREATE TRIGGER media_revision_no_update BEFORE UPDATE ON media_revision
BEGIN SELECT RAISE(ABORT, 'media_revision is immutable'); END;
CREATE TRIGGER media_revision_no_delete BEFORE DELETE ON media_revision
BEGIN SELECT RAISE(ABORT, 'media_revision cannot be deleted'); END;
CREATE TRIGGER media_component_no_update BEFORE UPDATE ON media_component
BEGIN SELECT RAISE(ABORT, 'media_component is immutable'); END;
CREATE TRIGGER media_component_no_delete BEFORE DELETE ON media_component
BEGIN SELECT RAISE(ABORT, 'media_component cannot be deleted'); END;
CREATE TRIGGER media_asset_id_immutable BEFORE UPDATE OF asset_id ON media_asset
BEGIN SELECT RAISE(ABORT, 'asset_id is immutable'); END;
CREATE TRIGGER media_asset_no_delete BEFORE DELETE ON media_asset
BEGIN SELECT RAISE(ABORT, 'media_asset cannot be deleted'); END;

-- Replica rules: starts MISSING; identity fixed; state changes only along replica_transition;
-- HEALTHY needs a fresh verification time (INV-013).
CREATE TRIGGER replica_starts_missing BEFORE INSERT ON replica WHEN NEW.state <> 'MISSING'
BEGIN SELECT RAISE(ABORT, 'a Replica starts in MISSING'); END;
CREATE TRIGGER replica_identity_immutable BEFORE UPDATE OF content_hash, location_ref ON replica
BEGIN SELECT RAISE(ABORT, 'replica identity is immutable'); END;
CREATE TRIGGER replica_state_machine BEFORE UPDATE OF state ON replica
WHEN NEW.state <> OLD.state AND NOT EXISTS (
    SELECT 1 FROM replica_transition WHERE from_state = OLD.state AND to_state = NEW.state)
BEGIN SELECT RAISE(ABORT, 'invalid Replica transition'); END;
CREATE TRIGGER replica_healthy_needs_verification BEFORE UPDATE OF state ON replica
WHEN NEW.state = 'HEALTHY' AND OLD.state <> 'HEALTHY'
     AND (NEW.last_verified_at IS NULL OR NEW.last_verified_at IS OLD.last_verified_at)
BEGIN SELECT RAISE(ABORT, 'HEALTHY requires a fresh verification time'); END;
CREATE TRIGGER replica_transition_table_fixed BEFORE UPDATE ON replica_transition
BEGIN SELECT RAISE(ABORT, 'replica_transition is fixed by the schema version'); END;
CREATE TRIGGER replica_transition_table_no_delete BEFORE DELETE ON replica_transition
BEGIN SELECT RAISE(ABORT, 'replica_transition is fixed by the schema version'); END;
CREATE TRIGGER replica_transition_table_no_insert BEFORE INSERT ON replica_transition
BEGIN SELECT RAISE(ABORT, 'replica_transition is fixed by the schema version'); END;
