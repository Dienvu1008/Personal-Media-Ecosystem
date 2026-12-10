//! Device registry, schema 1.3 (increment 02.1; device-identity.md sections 3.2, 4, 6, 7).

use pme_catalog::*;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        let p = std::env::temp_dir().join(format!(
            "pme reg {}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&p).unwrap();
        Dir(p)
    }
    fn db(&self) -> PathBuf {
        self.0.join("catalog.db")
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const T0: i64 = 1_800_000_000;
const TTL: i64 = 15 * 60;
const VALIDITY: i64 = 30 * 24 * 3600;

fn hex(n: u64, len: usize) -> String {
    format!("{n:0len$x}")
}

fn issue(w: &mut CatalogWriter, id: u64, secret: u64) -> String {
    let token_id = hex(id, 16);
    w.issue_pairing_token(&NewPairingToken {
        token_id: &token_id,
        secret_hash: &hex(secret, 64),
        roles: "device",
        issued_by: "local-admin:test",
        issued_at: T0,
        expires_at: T0 + TTL,
    })
    .unwrap();
    token_id
}

fn present(w: &mut CatalogWriter, token_id: &str, secret: u64, fp: u64, now: i64) -> PresentResult {
    w.present_pairing_token(&Presentation {
        token_id,
        secret_hash: &hex(secret, 64),
        fingerprint: &hex(fp, 64),
        public_key: &[1, 2, 3],
        display_name: "Phone",
        key_protection: "owner-only-file",
        device_class: "desktop",
        peer: "192.0.2.1:5000",
        now,
    })
    .unwrap()
}

fn enrolled(w: &mut CatalogWriter, n: u64) -> String {
    let t = issue(w, n, n);
    let PresentResult::Enrolling { device_id } = present(w, &t, n, n, T0 + 1) else {
        panic!("not enrolling")
    };
    device_id
}

fn active(w: &mut CatalogWriter, n: u64) -> String {
    let id = enrolled(w, n);
    assert!(matches!(
        w.confirm_device(&id, "local-admin:test", T0 + 2, VALIDITY)
            .unwrap(),
        ConfirmResult::Active(_)
    ));
    id
}

fn kinds(w: &CatalogWriter) -> Vec<String> {
    w.list_audit(0, 1000)
        .unwrap()
        .into_iter()
        .map(|a| a.kind)
        .collect()
}

#[test]
fn pairing_ceremony_records_an_active_device_with_audit() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap().to_string(), "1.5");
    let t = issue(&mut w, 1, 11);
    assert_eq!(w.open_pairing_tokens(T0).unwrap(), 1);
    let PresentResult::Enrolling { device_id } = present(&mut w, &t, 11, 0xabc, T0 + 10) else {
        panic!()
    };
    assert_eq!(w.open_pairing_tokens(T0 + 10).unwrap(), 0, "token consumed");
    let rec = w.device(&device_id).unwrap().unwrap();
    assert_eq!(rec.state, DeviceState::Enrolling);
    assert_eq!(rec.confirm_by, T0 + TTL);
    assert_eq!(rec.fingerprint, hex(0xabc, 64));
    let ConfirmResult::Active(rec) = w
        .confirm_device(&device_id, "local-admin:test", T0 + 20, VALIDITY)
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(rec.state, DeviceState::Active);
    assert_eq!(rec.paired_at, Some(T0 + 20));
    assert_eq!(rec.credential_expires_at, Some(T0 + 20 + VALIDITY));
    assert_eq!(
        w.device_by_fingerprint(&hex(0xabc, 64))
            .unwrap()
            .unwrap()
            .device_id,
        device_id
    );
    assert_eq!(
        kinds(&w),
        [
            "pairing.token_issued",
            "pairing.presented",
            "device.enrolled"
        ]
    );
    let (_, problems) = w.verify_audit_chain().unwrap();
    assert!(problems.is_empty());
}

/// DI-01: a token presented twice, after 15 minutes, or after 5 wrong attempts is refused.
#[test]
fn tokens_are_single_use_short_lived_and_voided_after_five_wrong_secrets() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();

    let t = issue(&mut w, 1, 11);
    assert!(matches!(
        present(&mut w, &t, 11, 1, T0 + 1),
        PresentResult::Enrolling { .. }
    ));
    assert_eq!(
        present(&mut w, &t, 11, 2, T0 + 2),
        PresentResult::Refused(PairingRefusal::AlreadyUsed)
    );

    let t = issue(&mut w, 2, 22);
    assert_eq!(
        present(&mut w, &t, 22, 3, T0 + TTL),
        PresentResult::Refused(PairingRefusal::Expired),
        "valid exactly until expires_at"
    );
    assert!(matches!(
        present(&mut w, &t, 22, 3, T0 + TTL - 1),
        PresentResult::Enrolling { .. }
    ));

    let t = issue(&mut w, 3, 33);
    for i in 1..=4 {
        assert_eq!(
            present(&mut w, &t, 99, 10 + i, T0 + 1),
            PresentResult::Refused(PairingRefusal::WrongSecret { voided: false })
        );
    }
    assert_eq!(
        present(&mut w, &t, 99, 20, T0 + 1),
        PresentResult::Refused(PairingRefusal::WrongSecret { voided: true })
    );
    assert_eq!(
        present(&mut w, &t, 33, 21, T0 + 1),
        PresentResult::Refused(PairingRefusal::Voided),
        "the right secret no longer works"
    );
    assert_eq!(
        present(&mut w, &hex(77, 16), 1, 22, T0 + 1),
        PresentResult::Refused(PairingRefusal::UnknownToken)
    );
    let refused = kinds(&w).iter().filter(|k| *k == "pairing.refused").count();
    assert_eq!(refused, 1 + 1 + 5 + 1 + 1, "every refusal is audited");
    assert_eq!(w.list_devices().unwrap().len(), 2);
}

#[test]
fn a_key_already_in_the_registry_cannot_pair_again_even_after_revocation() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let id = active(&mut w, 5);
    w.revoke_device(&id, "local-admin:test", RevocationReason::Lost, T0 + 3)
        .unwrap();
    let t = issue(&mut w, 6, 66);
    assert_eq!(
        present(&mut w, &t, 66, 5, T0 + 4),
        PresentResult::Refused(PairingRefusal::KnownKey)
    );
    // The refusal did not consume the token.
    assert!(matches!(
        present(&mut w, &t, 66, 6, T0 + 5),
        PresentResult::Enrolling { .. }
    ));
}

#[test]
fn confirmation_after_the_token_expired_rejects_the_entry() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let id = enrolled(&mut w, 1);
    assert_eq!(
        w.confirm_device(&id, "local-admin:test", T0 + TTL, VALIDITY)
            .unwrap(),
        ConfirmResult::Expired
    );
    let rec = w.device(&id).unwrap().unwrap();
    assert_eq!(rec.state, DeviceState::Rejected);
    assert_eq!(rec.end_reason.as_deref(), Some("not-confirmed-in-time"));
    assert!(
        w.confirm_device(&id, "local-admin:test", T0 + 1, VALIDITY)
            .is_err(),
        "Rejected is terminal"
    );

    let first = enrolled(&mut w, 2);
    // A token issued 100 s later has its own, later deadline.
    w.issue_pairing_token(&NewPairingToken {
        token_id: &hex(3, 16),
        secret_hash: &hex(3, 64),
        roles: "device",
        issued_by: "local-admin:test",
        issued_at: T0 + 100,
        expires_at: T0 + 100 + TTL,
    })
    .unwrap();
    let PresentResult::Enrolling { device_id: second } =
        present(&mut w, &hex(3, 16), 3, 3, T0 + 101)
    else {
        panic!()
    };
    assert_eq!(w.expire_enrollments("hub", T0 + TTL).unwrap(), vec![first]);
    assert_eq!(
        w.device(&second).unwrap().unwrap().state,
        DeviceState::Enrolling
    );
}

#[test]
fn rejection_and_revocation_are_terminal() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let a = enrolled(&mut w, 1);
    w.reject_device(&a, "local-admin:test", "fingerprint-mismatch", T0 + 3)
        .unwrap();
    assert!(
        w.revoke_device(&a, "x", RevocationReason::Lost, T0 + 4)
            .is_err()
    );

    let b = active(&mut w, 2);
    assert_eq!(w.revocation_list_version().unwrap(), 0);
    assert_eq!(
        w.revoke_device(&b, "local-admin:test", RevocationReason::Stolen, T0 + 5)
            .unwrap(),
        1
    );
    let rec = w.device(&b).unwrap().unwrap();
    assert_eq!(rec.state, DeviceState::Revoked);
    assert_eq!(rec.revocation_list_version, Some(1));
    assert_eq!(rec.end_reason.as_deref(), Some("stolen"));
    assert!(
        w.revoke_device(&b, "x", RevocationReason::Lost, T0 + 6)
            .is_err()
    );
    assert!(w.renew_credential(&b, T0 + 6, VALIDITY).is_err());
    assert!(w.confirm_device(&b, "x", T0 + 6, VALIDITY).is_err());

    // An Enrolling entry can be revoked too.
    let c = enrolled(&mut w, 3);
    assert_eq!(
        w.revoke_device(&c, "x", RevocationReason::Retired, T0 + 7)
            .unwrap(),
        2
    );
}

#[test]
fn renewal_extends_the_credential_of_an_active_device_only() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let e = enrolled(&mut w, 1);
    assert!(w.renew_credential(&e, T0 + 5, VALIDITY).is_err());
    let a = active(&mut w, 2);
    assert_eq!(
        w.renew_credential(&a, T0 + 100, VALIDITY).unwrap(),
        T0 + 100 + VALIDITY
    );
    let rec = w.device(&a).unwrap().unwrap();
    assert_eq!(rec.last_session_at, Some(T0 + 100));
    assert!(kinds(&w).contains(&"device.credential_renewed".to_string()));
}

#[test]
fn access_refusals_are_audited_in_the_chain() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let s1 = w
        .record_access_refusal("none", "192.0.2.9:1", "GET /v1/manifest", "unknown-device")
        .unwrap();
    let s2 = w
        .record_access_refusal(&hex(9, 64), "192.0.2.9:2", "connect", "revoked")
        .unwrap();
    assert_eq!(s2, s1 + 1);
    let events = w.list_audit(0, 10).unwrap();
    assert_eq!(events[1].subject, hex(9, 64));
    assert!(events[1].detail.contains("\"reason\":\"revoked\""));
    assert!(w.verify_audit_chain().unwrap().1.is_empty());
}

/// The schema refuses what the API never does: deletion, edits of identity fields, transitions
/// out of a terminal state and a shrinking revocation list.
#[test]
fn the_schema_enforces_the_registry_rules() {
    let d = Dir::new();
    let mut w = CatalogWriter::open(&d.db()).unwrap();
    let a = active(&mut w, 1);
    let r = enrolled(&mut w, 2);
    w.reject_device(&r, "x", "declined", T0 + 3).unwrap();
    w.revoke_device(&a, "x", RevocationReason::Lost, T0 + 4)
        .unwrap();
    drop(w);
    let raw = Connection::open(d.db()).unwrap();
    for sql in [
        format!("DELETE FROM device WHERE device_id='{a}'"),
        format!("UPDATE device SET state='Active' WHERE device_id='{a}'"),
        format!("UPDATE device SET display_name='x' WHERE device_id='{a}'"),
        format!("UPDATE device SET state='Active' WHERE device_id='{r}'"),
        "UPDATE device SET fingerprint='00' WHERE 1".to_string(),
        "DELETE FROM pairing_token".to_string(),
        "UPDATE pairing_token SET state='Open'".to_string(),
        "UPDATE pairing_token SET secret_hash=secret_hash".to_string(),
        "UPDATE revocation_list_version SET version=0".to_string(),
        "DELETE FROM revocation_list_version".to_string(),
    ] {
        assert!(raw.execute(&sql, []).is_err(), "must be refused: {sql}");
    }
    let n: i64 = raw
        .query_row("SELECT COUNT(*) FROM device", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 2);
}

#[test]
fn a_1_2_catalog_is_upgraded_with_an_empty_registry() {
    let d = Dir::new();
    drop(CatalogWriter::open(&d.db()).unwrap());
    // Turn it back into a 1.2 catalog: drop the 1.3 objects and the version.
    let raw = Connection::open(d.db()).unwrap();
    raw.execute_batch(
        "DROP TABLE held_receipt; DROP TABLE protection_receipt; DROP TABLE backup_run; DROP TABLE backup_object; DROP TABLE backup_key; DROP TABLE backup_target;
         DROP TABLE hub_asset; DROP TABLE sync_offer; DROP TABLE sync_change; DROP TABLE tombstone;
         DROP TABLE ingest_operation; DROP TABLE offline_period;
         DROP TABLE device; DROP TABLE pairing_token; DROP TABLE revocation_list_version;
         UPDATE meta SET v='1.2' WHERE k='schema_version';",
    )
    .unwrap();
    drop(raw);
    assert!(matches!(
        CatalogReader::open(&d.db()),
        Err(Error::NeedsMigration { .. })
    ));
    let w = CatalogWriter::open(&d.db()).unwrap();
    assert_eq!(w.schema_version().unwrap().to_string(), "1.5");
    assert!(w.list_devices().unwrap().is_empty());
    assert_eq!(w.revocation_list_version().unwrap(), 0);
}
