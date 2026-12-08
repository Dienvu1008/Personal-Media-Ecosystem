-- Catalog schema 1.4 (additive MINOR change, increment 02.2). Sync and Ingest_Receipt:
-- docs/12-roadmap/phase-02-2-sync-proposal.md (S2 to S14) and device-sync-and-ingestion.md.
-- Hub tables: ingest_operation, tombstone, sync_change, offline_period and new device columns.
-- Device tables: sync_offer, hub_asset. Both roles use the same schema. Times are Unix seconds.

-- ---- Hub: Device sync state ------------------------------------------------------------------
ALTER TABLE device ADD COLUMN device_class TEXT NOT NULL DEFAULT 'desktop'
    CHECK (device_class IN ('desktop', 'phone'));
ALTER TABLE device ADD COLUMN checkpoint_seq INTEGER NOT NULL DEFAULT 0 CHECK (checkpoint_seq >= 0);
ALTER TABLE device ADD COLUMN last_sync_at INTEGER;
ALTER TABLE device ADD COLUMN reconcile_required INTEGER NOT NULL DEFAULT 0
    CHECK (reconcile_required IN (0, 1));
CREATE TRIGGER device_class_fixed BEFORE UPDATE OF device_class ON device
BEGIN SELECT RAISE(ABORT, 'device class is fixed at pairing'); END;
CREATE TRIGGER device_checkpoint_forward BEFORE UPDATE OF checkpoint_seq ON device
    WHEN NEW.checkpoint_seq < OLD.checkpoint_seq
BEGIN SELECT RAISE(ABORT, 'a checkpoint never moves backward'); END;

-- Maximum_Offline_Period per Device class (deletion-lifecycle 3.1). Configuration, changed only by
-- the governed command, which audits it. Starting values: Assumption A-SY02.
CREATE TABLE offline_period (
    device_class TEXT NOT NULL PRIMARY KEY CHECK (device_class IN ('desktop', 'phone')),
    seconds      INTEGER NOT NULL CHECK (seconds > 0)
) STRICT;
INSERT INTO offline_period (device_class, seconds) VALUES ('desktop', 7776000), ('phone', 2592000);
CREATE TRIGGER offline_period_no_delete BEFORE DELETE ON offline_period
BEGIN SELECT RAISE(ABORT, 'an offline period cannot be removed'); END;

-- ---- Hub: ingest operations (device-sync sections 2 to 4) -----------------------------------
-- One row per stable operation identifier. The identity fields never change and the state only
-- moves forward: Receiving -> Staged -> Committed, or to Rejected. Receiving -> Receiving clears the
-- received chunks after a whole-content checksum mismatch.
CREATE TABLE ingest_operation (
    op_id           TEXT NOT NULL PRIMARY KEY
        CHECK (length(op_id) = 32 AND op_id NOT GLOB '*[^0-9a-f]*'),
    device_id       TEXT NOT NULL REFERENCES device (device_id),
    -- The Hub asset a later revision belongs to; NULL for an Original.
    target_asset    TEXT REFERENCES media_asset (asset_id),
    content_hash    TEXT NOT NULL
        CHECK (length(content_hash) = 64 AND content_hash NOT GLOB '*[^0-9a-f]*'),
    size            INTEGER NOT NULL CHECK (size >= 0),
    chunk_size      INTEGER NOT NULL CHECK (chunk_size > 0),
    -- The SHA-256 of every chunk, 64 hex digits each, concatenated in order.
    chunk_hashes    TEXT NOT NULL CHECK (length(chunk_hashes) % 64 = 0),
    -- One byte per chunk: 1 when the Hub holds that chunk, verified.
    received        BLOB NOT NULL,
    original_name   TEXT NOT NULL,
    source_mtime_ns INTEGER NOT NULL,
    -- Vault is never accepted before K1 (Reviewer decision Q1 of 02.2).
    privacy_class   TEXT NOT NULL CHECK (privacy_class IN ('Normal', 'Hidden')),
    state           TEXT NOT NULL CHECK (state IN ('Receiving', 'Staged', 'Committed', 'Rejected')),
    offered_at      INTEGER NOT NULL,
    receipt_id      TEXT UNIQUE,
    staged_at       INTEGER,
    asset_id        TEXT REFERENCES media_asset (asset_id),
    revision_id     TEXT UNIQUE REFERENCES media_revision (revision_id),
    reject_reason   TEXT,
    CHECK (length(received) * 64 = length(chunk_hashes)),
    CHECK ((state = 'Receiving') = (receipt_id IS NULL) OR state = 'Rejected'),
    CHECK ((state = 'Committed') = (revision_id IS NOT NULL)),
    CHECK ((state = 'Rejected') = (reject_reason IS NOT NULL))
) STRICT;
CREATE INDEX ingest_operation_by_device ON ingest_operation (device_id, offered_at);
CREATE TRIGGER ingest_operation_no_delete BEFORE DELETE ON ingest_operation
BEGIN SELECT RAISE(ABORT, 'ingest operations are never deleted'); END;
CREATE TRIGGER ingest_operation_identity_fixed BEFORE UPDATE OF op_id, device_id, target_asset,
    content_hash, size, chunk_size, chunk_hashes, original_name, source_mtime_ns, privacy_class,
    offered_at ON ingest_operation
BEGIN SELECT RAISE(ABORT, 'ingest operation identity fields are fixed'); END;
CREATE TRIGGER ingest_operation_forward BEFORE UPDATE OF state ON ingest_operation
    WHEN NOT (
        (OLD.state = 'Receiving' AND NEW.state IN ('Receiving', 'Staged', 'Rejected'))
        OR (OLD.state = 'Staged' AND NEW.state IN ('Staged', 'Committed', 'Rejected'))
        OR (OLD.state = NEW.state))
BEGIN SELECT RAISE(ABORT, 'invalid ingest operation state change'); END;
CREATE TRIGGER ingest_operation_terminal BEFORE UPDATE ON ingest_operation
    WHEN OLD.state IN ('Committed', 'Rejected')
BEGIN SELECT RAISE(ABORT, 'a committed or rejected ingest operation cannot change'); END;
CREATE TRIGGER ingest_operation_receipt_fixed BEFORE UPDATE OF receipt_id, staged_at ON ingest_operation
    WHEN OLD.receipt_id IS NOT NULL
BEGIN SELECT RAISE(ABORT, 'an Ingest_Receipt is never changed'); END;

-- ---- Hub: Tombstones (deletion-lifecycle section 2) ------------------------------------------
CREATE TABLE tombstone (
    tombstone_id    INTEGER PRIMARY KEY AUTOINCREMENT,
    asset_ref       TEXT NOT NULL REFERENCES media_asset (asset_id),
    revision_ref    TEXT NOT NULL UNIQUE REFERENCES media_revision (revision_id),
    authority_epoch INTEGER NOT NULL CHECK (authority_epoch >= 1),
    deletion_time   INTEGER NOT NULL,
    actor           TEXT NOT NULL,
    command_id      TEXT NOT NULL
) STRICT;
CREATE INDEX tombstone_by_asset ON tombstone (asset_ref);
CREATE TRIGGER tombstone_no_update BEFORE UPDATE ON tombstone
BEGIN SELECT RAISE(ABORT, 'a Tombstone is append-only'); END;
CREATE TRIGGER tombstone_no_delete BEFORE DELETE ON tombstone
BEGIN SELECT RAISE(ABORT, 'a Tombstone is append-only'); END;

-- ---- Hub: change log read by the manifest (device-sync 1.2 to 1.4) ---------------------------
CREATE TABLE sync_change (
    seq      INTEGER PRIMARY KEY AUTOINCREMENT,
    asset_id TEXT NOT NULL REFERENCES media_asset (asset_id),
    kind     TEXT NOT NULL CHECK (kind IN
        ('ingested', 'revision-added', 'trashed', 'restored', 'tombstoned', 'privacy-changed')),
    at       INTEGER NOT NULL
) STRICT;
CREATE TRIGGER sync_change_no_update BEFORE UPDATE ON sync_change
BEGIN SELECT RAISE(ABORT, 'sync_change is append-only'); END;
CREATE TRIGGER sync_change_no_delete BEFORE DELETE ON sync_change
BEGIN SELECT RAISE(ABORT, 'sync_change is append-only'); END;

-- ---- Device: what was offered to the Hub and what came back ----------------------------------
-- One row per local revision. op_id is the stable operation identifier, reused on every retry;
-- a new one is made only when the user chooses to send a revision as a new asset (S14).
CREATE TABLE sync_offer (
    revision_id     TEXT NOT NULL PRIMARY KEY REFERENCES media_revision (revision_id),
    op_id           TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16))))
        CHECK (length(op_id) = 32 AND op_id NOT GLOB '*[^0-9a-f]*'),
    state           TEXT NOT NULL DEFAULT 'queued'
        CHECK (state IN ('queued', 'staged', 'committed', 'conflict', 'local-only')),
    hub_asset_id    TEXT,
    hub_revision_id TEXT,
    -- The Ingest_Receipt as the Hub sent it (JSON). Transport evidence only, never protection.
    receipt         TEXT,
    note            TEXT,
    updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (state <> 'committed' OR hub_revision_id IS NOT NULL)
) STRICT;
CREATE TRIGGER sync_offer_no_delete BEFORE DELETE ON sync_offer
BEGIN SELECT RAISE(ABORT, 'sync offers are never deleted'); END;
-- A committed offer changes only when its Hub asset was tombstoned and the user chose to send it
-- again as a new asset.
CREATE TRIGGER sync_offer_committed_final BEFORE UPDATE ON sync_offer
    WHEN OLD.state = 'committed' AND NOT (NEW.state = 'queued' AND EXISTS (
        SELECT 1 FROM hub_asset h WHERE h.hub_asset_id = OLD.hub_asset_id AND h.state = 'tombstoned'))
BEGIN SELECT RAISE(ABORT, 'a committed offer cannot change'); END;

-- The Device's view of Hub assets it sent, from the manifest.
CREATE TABLE hub_asset (
    hub_asset_id   TEXT NOT NULL PRIMARY KEY,
    local_asset_id TEXT NOT NULL REFERENCES media_asset (asset_id),
    state          TEXT NOT NULL CHECK (state IN ('active', 'trashed', 'tombstoned')),
    seen_seq       INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TRIGGER hub_asset_tombstone_final BEFORE UPDATE OF state ON hub_asset
    WHEN OLD.state = 'tombstoned' AND NEW.state <> 'tombstoned'
BEGIN SELECT RAISE(ABORT, 'a tombstoned Hub asset stays tombstoned'); END;
CREATE TRIGGER hub_asset_no_delete BEFORE DELETE ON hub_asset
BEGIN SELECT RAISE(ABORT, 'hub_asset rows are never deleted'); END;
