-- Catalog schema 1.5 (additive MINOR change, increment 02.3): Interim_Backup and Protection_Receipt
-- (docs/12-roadmap/phase-02-3-proposal.md IB-1 to IB-6, PR-1 to PR-4). No key bytes are stored:
-- only wrapped keys, key ids and a Recovery_Code verifier. The target credential is not here.

-- Hub: the one Interim_Backup target and the result of its last qualification check.
CREATE TABLE backup_target (
    id            INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    endpoint      TEXT NOT NULL,
    region        TEXT NOT NULL,
    bucket        TEXT NOT NULL,
    configured_at INTEGER NOT NULL,
    configured_by TEXT NOT NULL,
    checked_at    INTEGER,
    qualified     INTEGER NOT NULL DEFAULT 0 CHECK (qualified IN (0, 1)),
    check_result  TEXT
) STRICT;
CREATE TRIGGER backup_target_no_delete BEFORE DELETE ON backup_target
BEGIN SELECT RAISE(ABORT, 'the backup target is replaced, never deleted'); END;

-- Hub: KB, wrapped twice (key-management 4.1 rule 2). Set once.
CREATE TABLE backup_key (
    id                INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    key_id            TEXT NOT NULL CHECK (length(key_id) = 32 AND key_id NOT GLOB '*[^0-9a-f]*'),
    kb_under_hub      BLOB NOT NULL,
    kb_under_recovery BLOB NOT NULL,
    verifier          TEXT NOT NULL CHECK (length(verifier) = 64),
    set_at            INTEGER NOT NULL,
    set_by            TEXT NOT NULL
) STRICT;
CREATE TRIGGER backup_key_no_update BEFORE UPDATE ON backup_key
BEGIN SELECT RAISE(ABORT, 'the backup key is set once'); END;
CREATE TRIGGER backup_key_no_delete BEFORE DELETE ON backup_key
BEGIN SELECT RAISE(ABORT, 'the backup key is set once'); END;

-- Hub: one row per Stored_Object written to the Interim_Backup, with its wrapped data key.
CREATE TABLE backup_object (
    content_hash TEXT NOT NULL PRIMARY KEY REFERENCES stored_object (content_hash),
    object_name  TEXT NOT NULL UNIQUE,
    key_id       TEXT NOT NULL,
    dek_under_kb BLOB NOT NULL,
    version_id   TEXT NOT NULL,
    size         INTEGER NOT NULL CHECK (size >= 0),
    run_id       TEXT NOT NULL,
    written_at   INTEGER NOT NULL,
    verified_at  INTEGER
) STRICT;
CREATE TRIGGER backup_object_no_delete BEFORE DELETE ON backup_object
BEGIN SELECT RAISE(ABORT, 'backup objects are never deleted'); END;
CREATE TRIGGER backup_object_fixed BEFORE UPDATE OF content_hash, object_name, key_id,
    dek_under_kb, version_id, size, run_id, written_at ON backup_object
BEGIN SELECT RAISE(ABORT, 'backup object fields are fixed'); END;

CREATE TABLE backup_run (
    run_id          TEXT NOT NULL PRIMARY KEY,
    started_at      INTEGER NOT NULL,
    finished_at     INTEGER,
    state           TEXT NOT NULL CHECK (state IN ('running', 'completed', 'failed')),
    objects_written INTEGER NOT NULL DEFAULT 0,
    detail          TEXT
) STRICT;
CREATE TRIGGER backup_run_no_delete BEFORE DELETE ON backup_run
BEGIN SELECT RAISE(ABORT, 'backup runs are never deleted'); END;

-- Hub: signed Protection_Receipts, one per asset revision (receipt revision 1). Append-only.
CREATE TABLE protection_receipt (
    seq         INTEGER PRIMARY KEY AUTOINCREMENT,
    revision_id TEXT NOT NULL UNIQUE REFERENCES media_revision (revision_id),
    receipt     TEXT NOT NULL,
    signature   TEXT NOT NULL,
    issued_at   INTEGER NOT NULL
) STRICT;
CREATE TRIGGER protection_receipt_no_update BEFORE UPDATE ON protection_receipt
BEGIN SELECT RAISE(ABORT, 'a Protection_Receipt is never changed'); END;
CREATE TRIGGER protection_receipt_no_delete BEFORE DELETE ON protection_receipt
BEGIN SELECT RAISE(ABORT, 'a Protection_Receipt is never deleted'); END;

-- Device: receipts received and checked against the pinned Hub key.
CREATE TABLE held_receipt (
    hub_revision_id TEXT NOT NULL PRIMARY KEY,
    hub_seq         INTEGER NOT NULL,
    receipt         TEXT NOT NULL,
    signature       TEXT NOT NULL,
    received_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;
CREATE TRIGGER held_receipt_no_update BEFORE UPDATE ON held_receipt
BEGIN SELECT RAISE(ABORT, 'a held receipt is never changed'); END;
CREATE TRIGGER held_receipt_no_delete BEFORE DELETE ON held_receipt
BEGIN SELECT RAISE(ABORT, 'a held receipt is never deleted'); END;
