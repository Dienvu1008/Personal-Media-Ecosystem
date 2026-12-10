//! The Interim_Backup, the restore and the Protection_Receipt against a real S3 target with
//! Object Lock (increment 02.3; Versity Gateway in tests, see common/s3env.rs).
//!
//! 02-A9: the Hub-loss drill. 02-A10: a deletion or Tombstone on the Hub leaves the copy, which
//! still restores. 02-A11: no qualifying Interim_Backup, no valuable-media ingestion and zero
//! receipts. 02-A12: nothing encrypted is written before the Recovery_Code is confirmed, and a
//! scan of the Hub and Device files finds no key bytes.

mod common {
    pub mod s3env;
}

use pme_hub::backup::restore;
use pme_hub::s3::{S3, S3Config, S3Error};
use pme_hub::{Hub, HubOptions, ManualClock, Running};
use pme_import::{ImportOptions, Importer};
use pme_keys::{Key, RecoverySecret, hex, label};
use pme_link::protocol::reason;
use pme_link::{DeviceDir, LinkError, PairProgress, protection};
use pme_storage::OriginalObjects;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

const T0: i64 = 1_800_000_000;
static N: AtomicU32 = AtomicU32::new(0);

struct Env {
    dir: PathBuf,
    clock: Arc<ManualClock>,
    hub: Option<Hub>,
    running: Option<Running>,
    s3: S3Config,
}

impl Env {
    /// A Hub with the ingest gate on (the default) and an S3 target that is not configured yet.
    fn new(test: &str) -> Option<Env> {
        let s3 = common::s3env::target(test)?;
        let dir = std::env::temp_dir().join(format!(
            "pme-backup-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut env = Env {
            dir,
            clock: Arc::new(ManualClock::new(T0)),
            hub: None,
            running: None,
            s3,
        };
        env.start("127.0.0.1:0");
        Some(env)
    }

    fn start(&mut self, listen: &str) {
        let opts = HubOptions {
            worker: Some(self.dir.join("no-worker")),
            ..HubOptions::default()
        };
        assert!(opts.require_interim_backup, "the gate is on by default");
        let hub = Hub::open(&self.dir.join("hub"), self.clock.clone(), opts).unwrap();
        self.running = Some(Running::start(hub.clone(), listen.parse().unwrap()).unwrap());
        self.hub = Some(hub);
    }

    fn stop(&mut self) -> String {
        let addr = self.addr();
        self.running = None;
        self.hub = None;
        addr
    }

    fn hub(&self) -> &Hub {
        self.hub.as_ref().unwrap()
    }

    fn addr(&self) -> String {
        self.running.as_ref().unwrap().address.to_string()
    }

    fn bucket(&self) -> S3 {
        S3::new(self.s3.clone()).unwrap()
    }

    /// `pme_hub backup configure --create` with the test credential.
    fn configure(&self) -> pme_hub::backup::CheckReport {
        let c = &self.s3;
        self.hub()
            .backup_configure(
                &c.endpoint,
                &c.region,
                &c.bucket,
                &c.access_key,
                &c.secret_key,
                true,
                "local-admin:test",
            )
            .unwrap()
    }

    fn device(&self, name: &str) -> Device {
        let state = DeviceDir::new(&self.dir.join(format!("{name}-state")));
        let code = self.hub().start_pairing("local-admin:test").unwrap();
        let p = state.begin_pairing(&self.addr(), &code.code, name).unwrap();
        self.hub()
            .confirm(&p.device_id, "local-admin:test")
            .unwrap();
        assert!(matches!(
            state.poll_pairing().unwrap(),
            PairProgress::Paired(..)
        ));
        let lib = Importer::open(
            &self.dir.join(format!("{name}-lib")),
            &self.dir.join("no-worker"),
            ImportOptions::default(),
        )
        .unwrap();
        Device {
            state,
            lib,
            photos: self.dir.join(format!("{name}-photos")),
        }
    }

    fn receipts(&self) -> u64 {
        self.hub().backup_status().unwrap().receipts
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        self.running = None;
        self.hub = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Device {
    state: DeviceDir,
    lib: Importer,
    photos: PathBuf,
}

fn jpeg(seed: u8, len: usize) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend((0..len.saturating_sub(4)).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)));
    v
}

fn sha(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}

impl Device {
    fn photo(&mut self, name: &str, seed: u8, len: usize) -> (String, Vec<u8>) {
        std::fs::create_dir_all(&self.photos).unwrap();
        let p = self.photos.join(name);
        let bytes = jpeg(seed, len);
        std::fs::write(&p, &bytes).unwrap();
        let r = self.lib.import_files(&self.photos, &[p]).unwrap();
        match &r.files[0].outcome {
            pme_import::FileOutcome::Imported { asset_id, .. } => (asset_id.clone(), bytes),
            other => panic!("{other:?}"),
        }
    }

    fn sync(&mut self) -> Result<pme_link::sync::SyncReport, LinkError> {
        let (cat, store) = self.lib.parts_mut();
        pme_link::sync::run(&self.state, cat, store, &mut |_| {})
    }

    /// "Protect my library": the code is shown, re-typed, then KB goes to the Hub.
    fn enable(&self) -> RecoverySecret {
        let kr = RecoverySecret::generate();
        let typed = kr.code().to_uppercase().replace('-', " ");
        let confirmed = RecoverySecret::check(&typed, &kr.verifier()).unwrap();
        let mut s = self.state.connect().unwrap();
        protection::enable(&mut s, &confirmed).unwrap();
        kr
    }
}

fn no_protection_path<T: std::fmt::Debug>(r: Result<T, LinkError>) {
    match r {
        Err(LinkError::Refused {
            status: 409,
            reason: r,
        }) => {
            assert_eq!(r, reason::NO_PROTECTION_PATH)
        }
        other => panic!("{other:?}"),
    }
}

/// 02-A11.
#[test]
fn a11_without_a_qualifying_interim_backup_nothing_is_ingested_and_no_receipt_is_issued() {
    let Some(env) = Env::new("a11") else {
        return;
    };
    let mut dev = env.device("phone");
    dev.photo("IMG_1.jpg", 1, 3000);

    // Nothing configured.
    let r = dev.sync().unwrap();
    assert_eq!((r.progress.committed, r.progress.failed), (0, 1), "{r:?}");
    assert_eq!(r.failures[0].1, reason::NO_PROTECTION_PATH);
    assert_eq!(env.hub().read(|c| c.count_assets().unwrap()), 0);
    assert!(env.hub().backup_run().is_err());

    // A target that does not qualify: Object Lock with a retention shorter than the minimum.
    let s3 = env.bucket();
    s3.create_bucket_with_lock().unwrap();
    s3.put_default_retention(1).unwrap();
    let c = &env.s3;
    let check = env
        .hub()
        .backup_configure(
            &c.endpoint,
            &c.region,
            &c.bucket,
            &c.access_key,
            &c.secret_key,
            false,
            "local-admin:test",
        )
        .unwrap();
    assert!(!check.qualified);
    assert!(check.findings[0].contains("at least 30 days"), "{check:?}");
    // A key without a qualifying target is still no protection path.
    let _kr = dev.enable();
    let r = dev.sync().unwrap();
    assert_eq!(r.failures[0].1, reason::NO_PROTECTION_PATH, "{r:?}");
    assert_eq!(env.hub().read(|c| c.count_assets().unwrap()), 0);
    assert!(env.hub().backup_run().is_err());
    assert_eq!(env.receipts(), 0);
    assert!(s3.list("objects/").unwrap().is_empty());
    assert!(
        env.hub()
            .read(|c| c.list_audit(0, 100_000).unwrap())
            .iter()
            .any(|a| a.kind == "access.refused" && a.detail.contains("no-protection-path"))
    );
}

#[test]
fn a_target_without_a_default_retention_or_with_a_wrong_credential_does_not_qualify() {
    let Some(env) = Env::new("non-qualifying") else {
        return;
    };
    let s3 = env.bucket();
    s3.create_bucket_with_lock().unwrap();
    let c = &env.s3;
    let check = env
        .hub()
        .backup_configure(
            &c.endpoint,
            &c.region,
            &c.bucket,
            &c.access_key,
            &c.secret_key,
            false,
            "local-admin:test",
        )
        .unwrap();
    assert!(!check.qualified, "{check:?}");
    let bad = env.hub().backup_configure(
        &c.endpoint,
        &c.region,
        &c.bucket,
        &c.access_key,
        "not-the-secret",
        false,
        "local-admin:test",
    );
    assert!(!bad.unwrap().qualified);
    let st = env.hub().backup_status().unwrap();
    assert!(st.configured && !st.qualified);
}

/// 02-A12, then the Standard path and its receipts.
#[test]
fn a12_nothing_is_written_before_the_code_is_confirmed_and_no_key_bytes_are_stored() {
    let Some(env) = Env::new("a12") else {
        return;
    };
    let mut dev = env.device("phone");
    let (asset, bytes) = dev.photo("IMG_1.jpg", 1, 3 * 1024 * 1024 + 17);
    let report = env.configure();
    assert!(report.qualified, "{report:?}");
    let s3 = env.bucket();

    // Qualifying target, no key yet: refused, and no object of any run is written.
    let r = dev.sync().unwrap();
    assert_eq!(r.progress.committed, 0);
    assert_eq!(r.failures[0].1, reason::NO_PROTECTION_PATH, "{r:?}");
    {
        // The refusal on the wire.
        let offer = pme_link::protocol::IngestOffer {
            protocol: pme_link::protocol::PROTOCOL_VERSION,
            op_id: "a1".repeat(16),
            hub_asset_id: None,
            content_hash: sha(&bytes),
            size: bytes.len() as u64,
            chunk_size: pme_link::protocol::CHUNK_SIZE,
            chunk_hashes: bytes
                .chunks(pme_link::protocol::CHUNK_SIZE as usize)
                .map(sha)
                .collect(),
            original_name: "IMG_1.jpg".into(),
            source_mtime_ns: 1,
            privacy: "Normal".into(),
        };
        let mut s = dev.state.connect().unwrap();
        no_protection_path(s.call(|c, t| c.offer(t, &offer)));
    }
    let err = env.hub().backup_run().unwrap_err().to_string();
    assert!(err.contains("Recovery_Code"), "{err}");
    assert!(s3.list("objects/").unwrap().is_empty());
    assert!(s3.list("runs/").unwrap().is_empty());

    // The code is confirmed on the Device; KB reaches the Hub once.
    let kr = dev.enable();
    {
        let mut s = dev.state.connect().unwrap();
        match protection::enable(&mut s, &RecoverySecret::generate()) {
            Err(LinkError::Protocol(m)) => assert!(m.contains("already")),
            other => panic!("{other:?}"),
        }
        // The Hub itself refuses a second key, whatever the Device does.
        let other = RecoverySecret::generate();
        let kb = Key::generate();
        let info = s.call(|c, t| c.backup_info(t)).unwrap();
        let hub_pk: [u8; 32] = pme_keys::unhex(&info.seal_public)
            .unwrap()
            .try_into()
            .unwrap();
        let msg = pme_link::protocol::SetBackupKey {
            protocol: pme_link::protocol::PROTOCOL_VERSION,
            key_id: kb.id(),
            verifier: other.verifier(),
            kb_under_recovery: hex(&other.kek().wrap(label::KB_UNDER_RECOVERY, &kb)),
            kb_sealed: hex(&pme_keys::seal_to(&hub_pk, kb.expose()).unwrap()),
        };
        match s.call(|c, t| c.set_backup_key(t, &msg)) {
            Err(LinkError::Refused {
                status: 409,
                reason: r,
            }) => {
                assert_eq!(r, reason::BACKUP_KEY_SET)
            }
            other => panic!("{other:?}"),
        }
        assert_ne!(
            env.hub().backup_status().unwrap().key_id,
            Some(kb.id()),
            "the first key stays"
        );
    }
    let r = dev.sync().unwrap();
    assert_eq!((r.progress.committed, r.progress.receipts), (1, 0), "{r:?}");
    let run = env.hub().backup_run().unwrap();
    assert_eq!(
        (run.objects_written, run.receipts_issued),
        (1, 1),
        "{run:?}"
    );
    assert_eq!(s3.list("objects/").unwrap().len(), 1);
    // The stored copy is ciphertext.
    let name = &s3.list("objects/").unwrap()[0];
    let stored = s3.get_bytes(name).unwrap();
    assert!(stored.starts_with(b"PMEOBJ1"));
    assert!(!stored.windows(64).any(|w| w == &bytes[1000..1064]));

    // The Device fetches and keeps the signed receipt; the asset shows as protected.
    let r = dev.sync().unwrap();
    assert_eq!(r.progress.receipts, 1, "{r:?}");
    assert_eq!(
        dev.lib
            .catalog()
            .asset_sync_state(&asset)
            .unwrap()
            .protected_at,
        Some(T0)
    );
    assert_eq!(dev.sync().unwrap().progress.receipts, 0, "kept once");

    // The scan: KR, the code, the KEK, KB and every DEK, raw and in hex, in every file.
    let rec = env.hub().read(|c| c.backup_key().unwrap().unwrap());
    let kb = kr
        .kek()
        .unwrap(label::KB_UNDER_RECOVERY, &rec.kb_under_recovery)
        .unwrap();
    let deks: Vec<Key> = env
        .hub()
        .read(|c| c.backup_objects().unwrap())
        .iter()
        .map(|o| kb.unwrap(label::DEK, &o.dek_under_kb).unwrap())
        .collect();
    let mut secrets: Vec<Vec<u8>> = vec![
        kr_bytes(&kr.code()).to_vec(),
        kr.code().into_bytes(),
        kr.code().replace('-', "").into_bytes(),
        kr.kek().expose().to_vec(),
        kb.expose().to_vec(),
    ];
    secrets.extend(deks.iter().map(|d| d.expose().to_vec()));
    let hexes: Vec<Vec<u8>> = secrets
        .iter()
        .take(1)
        .chain(secrets.iter().skip(3))
        .map(|s| hex(s).into_bytes())
        .collect();
    secrets.extend(hexes);
    let status = env
        .hub()
        .admin(&pme_hub::AdminRequest::BackupStatus, "local-admin:uid=1");
    let audit = env.hub().read(|c| c.list_audit(0, 100_000).unwrap());
    let mut texts = vec![status.result.to_string().into_bytes()];
    texts.extend(
        audit
            .iter()
            .map(|a| format!("{} {} {}", a.kind, a.subject, a.detail).into_bytes()),
    );
    assert!(deks.len() == 1 && kb.id() == rec.key_id);
    let found = scan(&env.dir, &secrets) + scan_texts(&texts, &secrets);
    assert_eq!(found, 0, "key bytes found in Hub or Device files");
    // The scan does find a planted key (so a zero above means something).
    std::fs::write(env.dir.join("planted.log"), hex(kb.expose())).unwrap();
    assert_eq!(scan(&env.dir, &secrets), 1);
}

/// KR from a Recovery_Code (the base32 body without its checksum).
fn kr_bytes(code: &str) -> [u8; 32] {
    const A: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
    let (mut acc, mut bits, mut out) = (0u64, 0u32, Vec::new());
    for c in code.bytes().filter(|c| *c != b'-') {
        acc = (acc << 5) | A.iter().position(|a| *a == c).unwrap() as u64;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out[..32].try_into().unwrap()
}

fn scan_texts(texts: &[Vec<u8>], secrets: &[Vec<u8>]) -> usize {
    texts
        .iter()
        .map(|t| {
            secrets
                .iter()
                .filter(|s| t.windows(s.len()).any(|w| w == s.as_slice()))
                .count()
        })
        .sum()
}

/// Counts (file, secret) pairs where the secret occurs in the file, under `dir`.
fn scan(dir: &Path, secrets: &[Vec<u8>]) -> usize {
    let mut n = 0;
    let mut files = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(b) = std::fs::read(&p) {
                files += 1;
                for s in secrets {
                    if b.windows(s.len()).any(|w| w == s.as_slice()) {
                        eprintln!("found a secret in {}", p.display());
                        n += 1;
                    }
                }
            }
        }
    }
    assert!(files > 5, "the scan read the Hub and Device files");
    n
}

/// 02-A9 and 02-A10: the Hub-loss drill after a deletion.
#[test]
fn a09_a10_after_a_deletion_and_the_loss_of_the_hub_the_bucket_and_the_code_restore_everything() {
    let Some(mut env) = Env::new("a09") else {
        return;
    };
    let mut dev = env.device("laptop");
    assert!(env.configure().qualified);
    let kr = dev.enable();
    let mut sent = Vec::new();
    for (i, len) in [2000usize, 2 * 1024 * 1024 + 5, 70_000]
        .into_iter()
        .enumerate()
    {
        sent.push(dev.photo(&format!("IMG_{i}.jpg"), i as u8 + 1, len).1);
    }
    let r = dev.sync().unwrap();
    assert_eq!(r.progress.committed, 3, "{r:?}");
    let first = env.hub().backup_run().unwrap();
    assert_eq!((first.objects_written, first.receipts_issued), (3, 3));
    assert_eq!(env.hub().backup_verify().unwrap(), (3, 0));

    // 02-A10: "delete now" on the Hub. The copy stays, cannot be removed with the Hub's
    // credential, and a later run still lists it.
    let gone = env
        .hub()
        .assets()
        .unwrap()
        .0
        .into_iter()
        .find(|a| a.original_name == "IMG_1.jpg")
        .unwrap()
        .asset_id;
    env.hub().delete_now(&gone, "local-admin:test").unwrap();
    let s3 = env.bucket();
    let objects = env.hub().read(|c| c.backup_objects().unwrap());
    for o in &objects {
        match s3.delete(&o.object_name, Some(&o.version_id)) {
            Err(S3Error::Status { status, .. }) => assert_eq!(status, 403),
            other => panic!("a locked copy was deleted: {other:?}"),
        }
    }
    env.clock.advance(3600);
    let second = env.hub().backup_run().unwrap();
    assert_eq!((second.objects_written, second.receipts_issued), (0, 0));
    assert!(second.index_written, "the Tombstone changed the export");
    assert_eq!(s3.list("runs/").unwrap().len(), 2);
    let third = env.hub().backup_run().unwrap();
    assert!(!third.index_written, "nothing changed");
    assert_eq!(s3.list("runs/").unwrap().len(), 2);
    let code = kr.code();
    drop(kr);

    // 02-A9: the Hub is lost. Only the bucket and the code remain.
    env.stop();
    std::fs::remove_dir_all(env.dir.join("hub")).unwrap();
    let to = env.dir.join("restored");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("x"), b"x").unwrap();
    assert!(
        restore(env.s3.clone(), &code, &to).is_err(),
        "never overwrites"
    );
    std::fs::remove_file(to.join("x")).unwrap();
    let mut wrong = RecoverySecret::generate().code();
    assert!(restore(env.s3.clone(), &wrong, &to).is_err());
    wrong = code.replace(&code[..1], if &code[..1] == "a" { "b" } else { "a" });
    assert!(restore(env.s3.clone(), &wrong, &to).is_err());
    let rep = restore(env.s3.clone(), &code, &to).unwrap();
    assert_eq!(rep.run_id, second.run_id);
    assert!(rep.failures.is_empty(), "{:?}", rep.failures);
    assert_eq!((rep.assets, rep.revisions, rep.objects), (3, 3, 3));
    assert!(
        rep.statement
            .starts_with("interim copy, restore tested on "),
        "{}",
        rep.statement
    );
    assert!(!rep.statement.to_lowercase().contains("validated"));

    // Every restored object matches its checksum; the deleted asset comes back in the Trash.
    let cat = pme_catalog::CatalogWriter::open(&to.join("catalog.db")).unwrap();
    let store = pme_storage::OriginalStore::open(&to.join("originals")).unwrap();
    let hashes = cat.list_stored_objects().unwrap();
    assert_eq!(hashes.len(), 3);
    for b in &sent {
        let h = pme_catalog::ContentHash::parse(&sha(b)).unwrap();
        assert!(hashes.contains(&h));
        let mut f = store.open(&h).unwrap();
        let mut got = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut got).unwrap();
        assert_eq!(sha(&got), sha(b));
    }
    let restored = cat.get_asset(&gone).unwrap().unwrap();
    assert_eq!(restored.lifecycle, pme_catalog::Lifecycle::Trashed);
    let active = cat
        .all_asset_ids()
        .unwrap()
        .iter()
        .filter(|id| {
            cat.get_asset(id).unwrap().unwrap().lifecycle == pme_catalog::Lifecycle::Active
        })
        .count();
    assert_eq!(active, 2);
}

/// A receipt the Hub did not sign, or one changed after signing, is refused and not kept.
#[test]
fn a_forged_receipt_is_refused_by_the_device() {
    let Some(mut env) = Env::new("forged") else {
        return;
    };
    let mut dev = env.device("phone");
    assert!(env.configure().qualified);
    let _kr = dev.enable();
    let (good, _) = dev.photo("IMG_1.jpg", 1, 2000);
    let (forged, _) = dev.photo("IMG_2.jpg", 2, 2000);
    assert_eq!(dev.sync().unwrap().progress.committed, 2);
    let forged_rev = {
        let a = env
            .hub()
            .assets()
            .unwrap()
            .0
            .into_iter()
            .find(|a| a.original_name == "IMG_2.jpg")
            .unwrap()
            .asset_id;
        env.hub()
            .read(|c| c.list_revisions(&a).unwrap()[0].revision_id.clone())
    };

    // At the Hub, before any run: a receipt for the second revision signed by another key.
    let addr = env.stop();
    let other = pme_identity::Identity::generate().unwrap();
    let text = format!(
        "{{\"format\":\"{}\",\"hub_revision_id\":\"{forged_rev}\"}}",
        pme_link::protocol::RECEIPT_FORMAT
    );
    {
        let mut w =
            pme_catalog::CatalogWriter::open(&env.dir.join("hub").join("catalog.db")).unwrap();
        w.insert_receipt(
            &forged_rev,
            &text,
            &hex(&other.sign(text.as_bytes()).unwrap()),
            T0,
        )
        .unwrap();
    }
    env.start(&addr);
    let run = env.hub().backup_run().unwrap();
    assert_eq!(
        run.receipts_issued, 1,
        "the second already has a (forged) one"
    );

    let r = dev.sync().unwrap();
    assert_eq!(r.progress.receipts, 1, "{r:?}");
    let cat = dev.lib.catalog();
    assert_eq!(cat.asset_sync_state(&good).unwrap().protected, 1);
    assert_eq!(cat.asset_sync_state(&forged).unwrap().protected, 0);
    assert!(cat.held_receipt(&forged_rev).unwrap().is_none());
    assert!(
        cat.list_audit(0, 100_000)
            .unwrap()
            .iter()
            .any(|a| a.kind == "protection.receipt-refused" && a.subject == forged_rev)
    );

    // The genuine receipt verifies; changed text, another key or another Hub do not.
    let pin = dev.state.paired().unwrap().unwrap();
    let mut s = dev.state.connect().unwrap();
    let list = s.call(|c, t| c.receipts(t, 0)).unwrap();
    drop(s);
    let e = list
        .receipts
        .iter()
        .find(|e| e.hub_revision_id != forged_rev)
        .unwrap();
    let ok = protection::verify_receipt(&pin.hub, &list.hub_public_key, &e.receipt, &e.signature)
        .unwrap();
    assert_eq!(ok.statement, pme_link::protocol::RECEIPT_STATEMENT);
    assert_eq!(ok.copies.len(), 2);
    let tampered = e.receipt.replace("\"size\":2000", "\"size\":2001");
    assert_ne!(tampered, e.receipt);
    assert!(
        protection::verify_receipt(&pin.hub, &list.hub_public_key, &tampered, &e.signature)
            .is_none()
    );
    let other_pk = hex(&other.public_key().unwrap());
    let other_sig = hex(&other.sign(e.receipt.as_bytes()).unwrap());
    assert!(protection::verify_receipt(&pin.hub, &other_pk, &e.receipt, &other_sig).is_none());
    assert!(
        protection::verify_receipt(
            &other.fingerprint(),
            &list.hub_public_key,
            &e.receipt,
            &e.signature
        )
        .is_none()
    );
}

/// A copy whose re-read failed is not a verified copy: no receipt until it verifies again.
#[test]
fn a_copy_that_failed_its_reread_gets_no_receipt() {
    let Some(mut env) = Env::new("failed-copy") else {
        return;
    };
    let mut dev = env.device("phone");
    assert!(env.configure().qualified);
    let _kr = dev.enable();
    let (_, bytes) = dev.photo("IMG_1.jpg", 1, 2000);
    assert_eq!(dev.sync().unwrap().progress.committed, 1);
    // The Hub records a copy, and a later re-read of it fails.
    let addr = env.stop();
    {
        let mut w =
            pme_catalog::CatalogWriter::open(&env.dir.join("hub").join("catalog.db")).unwrap();
        let key = w.backup_key().unwrap().unwrap();
        w.record_backup_object(
            &sha(&bytes),
            "objects/never-written",
            &key.key_id,
            &[0u8; 72],
            "v1",
            bytes.len() as u64,
            "run-x",
            T0,
        )
        .unwrap();
        w.record_backup_verification(&sha(&bytes), false, T0)
            .unwrap();
    }
    env.start(&addr);
    let run = env.hub().backup_run().unwrap();
    assert_eq!(
        (run.objects_written, run.receipts_issued),
        (0, 0),
        "{run:?}"
    );
    assert_eq!(env.hub().backup_verify().unwrap(), (0, 1));
    assert_eq!(env.hub().backup_run().unwrap().receipts_issued, 0);
    assert_eq!(env.receipts(), 0);
    assert_eq!(dev.sync().unwrap().progress.receipts, 0);
}
