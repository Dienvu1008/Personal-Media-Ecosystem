-- Catalog schema 1.3 (additive MINOR change, increment 02.1). The Device registry of the Hub:
-- device-identity.md sections 3.2, 4 and 6; proposal N2. Times are Unix seconds from the Hub's
-- clock. Nothing here is ever deleted; a Revoked or Rejected entry stays for good.

-- One-time pairing tokens. Only a SHA-256 digest of the secret is stored.
CREATE TABLE pairing_token (
    token_id        TEXT NOT NULL PRIMARY KEY
        CHECK (length(token_id) = 16 AND token_id NOT GLOB '*[^0-9a-f]*'),
    secret_hash     TEXT NOT NULL
        CHECK (length(secret_hash) = 64 AND secret_hash NOT GLOB '*[^0-9a-f]*'),
    roles           TEXT NOT NULL CHECK (roles IN ('device')),
    issued_by       TEXT NOT NULL,
    issued_at       INTEGER NOT NULL,
    expires_at      INTEGER NOT NULL CHECK (expires_at > issued_at),
    -- Open until presented once (Used) or until 5 wrong secrets (Voided, A-I02). Expiry is a
    -- comparison with expires_at, not a state.
    state           TEXT NOT NULL DEFAULT 'Open' CHECK (state IN ('Open', 'Used', 'Voided')),
    failed_attempts INTEGER NOT NULL DEFAULT 0 CHECK (failed_attempts BETWEEN 0 AND 5)
) STRICT;
CREATE TRIGGER pairing_token_no_delete BEFORE DELETE ON pairing_token
BEGIN SELECT RAISE(ABORT, 'pairing_token cannot be deleted'); END;
CREATE TRIGGER pairing_token_fixed BEFORE UPDATE OF token_id, secret_hash, roles, issued_by,
    issued_at, expires_at ON pairing_token
BEGIN SELECT RAISE(ABORT, 'pairing_token identity fields are fixed'); END;
CREATE TRIGGER pairing_token_final BEFORE UPDATE OF state ON pairing_token
    WHEN OLD.state <> 'Open' AND NEW.state <> OLD.state
BEGIN SELECT RAISE(ABORT, 'a used or voided pairing token cannot change state'); END;

-- The Device registry. The fingerprint (SHA-256 of the SubjectPublicKeyInfo) is the pin; it is
-- unique for all time, so a revoked key can never pair again (principle 6).
CREATE TABLE device (
    device_id          TEXT NOT NULL PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    display_name       TEXT NOT NULL CHECK (length(display_name) BETWEEN 1 AND 100),
    fingerprint        TEXT NOT NULL UNIQUE
        CHECK (length(fingerprint) = 64 AND fingerprint NOT GLOB '*[^0-9a-f]*'),
    public_key         BLOB NOT NULL,
    roles              TEXT NOT NULL CHECK (roles IN ('device')),
    key_protection     TEXT NOT NULL CHECK (key_protection IN ('platform-store', 'owner-only-file')),
    token_id           TEXT NOT NULL UNIQUE REFERENCES pairing_token (token_id),
    state              TEXT NOT NULL CHECK (state IN ('Enrolling', 'Active', 'Revoked', 'Rejected')),
    presented_at       INTEGER NOT NULL,
    paired_at          INTEGER,
    paired_by          TEXT,
    credential_expires_at INTEGER,
    last_session_at    INTEGER,
    ended_at           INTEGER,
    ended_by           TEXT,
    -- Rejected: why pairing ended. Revoked: lost, stolen, suspected-compromise or retired.
    end_reason         TEXT,
    revocation_list_version INTEGER,
    CHECK (state <> 'Active' OR paired_at IS NOT NULL),
    CHECK (state NOT IN ('Enrolling', 'Rejected') OR paired_at IS NULL),
    CHECK ((state IN ('Revoked', 'Rejected')) = (ended_at IS NOT NULL)),
    CHECK ((state = 'Revoked') = (revocation_list_version IS NOT NULL)),
    CHECK (state <> 'Revoked' OR end_reason IN ('lost', 'stolen', 'suspected-compromise', 'retired'))
) STRICT;
CREATE TRIGGER device_no_delete BEFORE DELETE ON device
BEGIN SELECT RAISE(ABORT, 'device entries are never deleted'); END;
CREATE TRIGGER device_identity_fixed BEFORE UPDATE OF device_id, fingerprint, public_key, roles,
    key_protection, token_id, presented_at ON device
BEGIN SELECT RAISE(ABORT, 'device identity fields are fixed'); END;
-- Allowed: Enrolling -> Active, Rejected or Revoked; Active -> Revoked. Revoked and Rejected are
-- terminal (device-identity section 7).
CREATE TRIGGER device_transition BEFORE UPDATE OF state ON device
    WHEN NEW.state <> OLD.state AND NOT (
        (OLD.state = 'Enrolling' AND NEW.state IN ('Active', 'Rejected', 'Revoked'))
        OR (OLD.state = 'Active' AND NEW.state = 'Revoked'))
BEGIN SELECT RAISE(ABORT, 'invalid device state transition'); END;
CREATE TRIGGER device_terminal BEFORE UPDATE ON device
    WHEN OLD.state IN ('Revoked', 'Rejected')
BEGIN SELECT RAISE(ABORT, 'a revoked or rejected device entry cannot change'); END;

-- The revocation list version (device-identity 6.3). One row; it only grows.
CREATE TABLE revocation_list_version (
    id      INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    version INTEGER NOT NULL CHECK (version >= 0)
) STRICT;
INSERT INTO revocation_list_version (id, version) VALUES (1, 0);
CREATE TRIGGER revocation_list_version_grows BEFORE UPDATE ON revocation_list_version
    WHEN NEW.version <= OLD.version OR NEW.id <> OLD.id
BEGIN SELECT RAISE(ABORT, 'the revocation list version only grows'); END;
CREATE TRIGGER revocation_list_version_no_delete BEFORE DELETE ON revocation_list_version
BEGIN SELECT RAISE(ABORT, 'the revocation list cannot be deleted'); END;
