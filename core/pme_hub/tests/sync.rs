//! Sync and Ingest_Receipt over real TLS on the loopback interface (increment 02.2).
//!
//! 02-A2: the same ingest operation sent twice gives one revision and one Replica, and the second
//! call returns the first outcome. 02-A3: a transfer cut before the last chunk, and a transfer
//! with one corrupted chunk, each commit zero Replicas and zero revisions. 02-A5: a Device beyond
//! its Maximum_Offline_Period that uploads a deleted asset without reconciling is not accepted.
//! 02-A8: an asset set to Hidden or Vault is absent from every surface that exists in the phase.

use pme_catalog::{ConflictChoice, Privacy, ReplicaState};
use pme_hub::{Hub, HubOptions, ManualClock, Running};
use pme_import::{ImportOptions, Importer};
use pme_link::protocol::{CHUNK_SIZE, IngestOffer, IngestStatus, PROTOCOL_VERSION, reason};
use pme_link::{DeviceDir, HubClient, LinkError, PairProgress};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

const T0: i64 = 1_800_000_000;
const DAY: i64 = 86_400;
static N: AtomicU32 = AtomicU32::new(0);

struct Env {
    dir: PathBuf,
    clock: Arc<ManualClock>,
    hub: Option<Hub>,
    running: Option<Running>,
}

impl Env {
    fn new() -> Env {
        let dir = std::env::temp_dir().join(format!(
            "pme-sync-{}-{}",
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
        };
        env.start("127.0.0.1:0");
        env
    }

    fn start(&mut self, listen: &str) {
        let opts = HubOptions {
            // No worker in tests: files are kept with their file time (the sandboxed reader has
            // its own tests in pme_import).
            worker: Some(self.dir.join("no-worker")),
            // These are the 02.2 tests; the 02.3 ingest gate has its own tests (backup.rs).
            require_interim_backup: false,
            ..HubOptions::default()
        };
        let hub = Hub::open(&self.dir.join("hub"), self.clock.clone(), opts).unwrap();
        self.running = Some(Running::start(hub.clone(), listen.parse().unwrap()).unwrap());
        self.hub = Some(hub);
    }

    fn restart(&mut self) {
        let addr = self.addr();
        self.running = None;
        self.hub = None;
        self.start(&addr);
    }

    fn hub(&self) -> &Hub {
        self.hub.as_ref().unwrap()
    }

    fn addr(&self) -> String {
        self.running.as_ref().unwrap().address.to_string()
    }

    /// A paired Device with its own library at `<dir>/<name>-lib`.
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

    fn hub_count(&self) -> (u64, u64) {
        self.hub()
            .read(|c| (c.count_assets().unwrap(), c.count_stored_objects().unwrap()))
    }

    fn audit_kinds(&self) -> Vec<(String, String)> {
        self.hub().read(|c| {
            c.list_audit(0, 100_000)
                .unwrap()
                .into_iter()
                .map(|a| (a.kind, a.detail))
                .collect()
        })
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

/// JPEG-looking bytes of `len`, different per seed.
fn jpeg(seed: u8, len: usize) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend((0..len.saturating_sub(4)).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)));
    v
}

impl Device {
    /// Writes and imports one photo; returns its local asset id.
    fn photo(&mut self, name: &str, seed: u8, len: usize) -> String {
        std::fs::create_dir_all(&self.photos).unwrap();
        let p = self.photos.join(name);
        std::fs::write(&p, jpeg(seed, len)).unwrap();
        let r = self.lib.import_files(&self.photos, &[p]).unwrap();
        match &r.files[0].outcome {
            pme_import::FileOutcome::Imported { asset_id, .. } => asset_id.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn edit(&mut self, asset: &str, name: &str, seed: u8) {
        let p = self.photos.join(name);
        std::fs::write(&p, jpeg(seed, 3000)).unwrap();
        self.lib.add_revision(asset, &p).unwrap();
    }

    fn sync(&mut self) -> Result<pme_link::sync::SyncReport, LinkError> {
        let (cat, store) = self.lib.parts_mut();
        pme_link::sync::run(&self.state, cat, store, &mut |_| {})
    }

    fn session(&self) -> pme_link::Session<'_> {
        self.state.connect().unwrap()
    }
}

fn sha(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

/// A hand-made offer for `bytes`, so tests can send chunks one by one.
fn offer_for(op: &str, bytes: &[u8], target: Option<&str>) -> IngestOffer {
    IngestOffer {
        protocol: PROTOCOL_VERSION,
        op_id: op.to_string(),
        hub_asset_id: target.map(str::to_string),
        content_hash: sha(bytes),
        size: bytes.len() as u64,
        chunk_size: CHUNK_SIZE,
        chunk_hashes: bytes.chunks(CHUNK_SIZE as usize).map(sha).collect(),
        original_name: "IMG_9.jpg".into(),
        source_mtime_ns: 1_600_000_000_000_000_000,
        privacy: "Normal".into(),
    }
}

fn chunk(bytes: &[u8], n: usize) -> Vec<u8> {
    bytes.chunks(CHUNK_SIZE as usize).nth(n).unwrap().to_vec()
}

fn put(
    s: &mut pme_link::Session<'_>,
    op: &str,
    n: u32,
    b: Vec<u8>,
) -> Result<IngestStatus, LinkError> {
    s.call(|c: &mut HubClient, t| c.put_chunk(t, op, n, b.clone()))
}

/// 02-A2.
#[test]
fn a02_the_same_operation_sent_twice_gives_one_revision_and_one_replica() {
    let env = Env::new();
    let dev = env.device("laptop");
    let bytes = jpeg(1, 9 * 1024 * 1024); // three chunks
    let op = "a2".repeat(16);
    let mut s = dev.session();
    let o = offer_for(&op, &bytes, None);
    let st = s.call(|c, t| c.offer(t, &o)).unwrap();
    assert_eq!(
        (st.state.as_str(), st.missing.clone()),
        ("Receiving", vec![0, 1, 2])
    );
    let mut last = st;
    for n in 0..3 {
        last = put(&mut s, &op, n, chunk(&bytes, n as usize)).unwrap();
    }
    assert_eq!(last.state, "Committed");
    let receipt = last.receipt.clone().expect("Ingest_Receipt");
    assert_eq!(
        receipt.meaning,
        "transport acknowledgement only; not protection"
    );
    let (asset, revision) = (
        last.hub_asset_id.clone().unwrap(),
        last.hub_revision_id.clone().unwrap(),
    );

    // The same operation again: the first outcome, nothing applied.
    let again = s.call(|c, t| c.offer(t, &o)).unwrap();
    assert_eq!(again.state, "Committed");
    assert_eq!(again.hub_asset_id.as_deref(), Some(asset.as_str()));
    assert_eq!(again.hub_revision_id.as_deref(), Some(revision.as_str()));
    assert_eq!(again.receipt, Some(receipt));
    let chunk_again = put(&mut s, &op, 1, chunk(&bytes, 1)).unwrap();
    assert_eq!(
        chunk_again.hub_revision_id.as_deref(),
        Some(revision.as_str())
    );

    assert_eq!(env.hub_count(), (1, 1));
    env.hub().read(|c| {
        assert_eq!(c.list_revisions(&asset).unwrap().len(), 1);
        let h = pme_catalog::ContentHash::parse(&sha(&bytes)).unwrap();
        assert_eq!(
            c.replica_state(&h, "local-primary").unwrap(),
            Some(ReplicaState::Healthy)
        );
    });
    let committed = env
        .audit_kinds()
        .iter()
        .filter(|(k, _)| k == "ingest.committed")
        .count();
    assert_eq!(committed, 1);
}

/// 02-A2 through the Device engine: a second run sends nothing and the Hub keeps one copy.
#[test]
fn a02_a_second_sync_run_creates_nothing() {
    let env = Env::new();
    let mut dev = env.device("laptop");
    let a = dev.photo("IMG_1.jpg", 1, 5 * 1024 * 1024);
    dev.edit(&a, "IMG_1_edit.jpg", 2);
    dev.photo("IMG_2.jpg", 3, 2000);
    let r = dev.sync().unwrap();
    assert_eq!(
        (r.progress.total, r.progress.committed, r.progress.failed),
        (3, 3, 0),
        "{r:?}"
    );
    assert!(r.progress.sent_bytes >= 5 * 1024 * 1024);
    let st = dev.lib.catalog().asset_sync_state(&a).unwrap();
    assert_eq!((st.revisions, st.committed), (2, 2));
    assert_eq!(env.hub_count(), (2, 3));
    let r2 = dev.sync().unwrap();
    assert_eq!((r2.progress.total, r2.progress.committed), (0, 0));
    assert_eq!(env.hub_count(), (2, 3));
    // The Hub asset of the photo has both revisions, Original first.
    let (list, _) = env.hub().assets().unwrap();
    let two = list.iter().find(|x| x.revisions == 2).unwrap();
    assert_eq!(two.original_name, "IMG_1.jpg");
}

/// 02-A3.
#[test]
fn a03_a_cut_transfer_and_a_corrupted_chunk_commit_nothing() {
    let env = Env::new();
    let dev = env.device("phone");
    let bytes = jpeg(7, 9 * 1024 * 1024);
    let mut s = dev.session();

    // Cut before the last chunk.
    let cut = "c1".repeat(16);
    s.call(|c, t| c.offer(t, &offer_for(&cut, &bytes, None)))
        .unwrap();
    put(&mut s, &cut, 0, chunk(&bytes, 0)).unwrap();
    let st = put(&mut s, &cut, 1, chunk(&bytes, 1)).unwrap();
    assert_eq!(
        (st.state.as_str(), st.missing.clone()),
        ("Receiving", vec![2])
    );
    assert!(
        st.receipt.is_none(),
        "no Ingest_Receipt for a partial transfer"
    );
    assert_eq!(env.hub_count(), (0, 0));

    // One corrupted chunk: refused and not kept.
    let bad = "c2".repeat(16);
    let other = jpeg(8, 9 * 1024 * 1024);
    s.call(|c, t| c.offer(t, &offer_for(&bad, &other, None)))
        .unwrap();
    put(&mut s, &bad, 0, chunk(&other, 0)).unwrap();
    let mut broken = chunk(&other, 1);
    broken[100] ^= 0xFF;
    match put(&mut s, &bad, 1, broken) {
        Err(LinkError::Refused {
            status: 422,
            reason: r,
        }) => assert_eq!(r, reason::CHUNK_CHECKSUM),
        other => panic!("{other:?}"),
    }
    let st = put(&mut s, &bad, 2, chunk(&other, 2)).unwrap();
    assert_eq!(st.missing, vec![1], "the corrupted chunk is still missing");
    assert_eq!(env.hub_count(), (0, 0));
    env.hub().read(|c| {
        assert_eq!(c.list_assets().unwrap().0.len(), 0);
        assert_eq!(c.count_assets().unwrap(), 0);
    });
    assert!(
        env.audit_kinds()
            .iter()
            .any(|(_, d)| d.contains("chunk-checksum"))
    );

    // Resuming sends only what is missing, and then it commits.
    let st = s.call(|c, t| c.ingest_status(t, &bad)).unwrap();
    assert_eq!(st.missing, vec![1]);
    let st = put(&mut s, &bad, 1, chunk(&other, 1)).unwrap();
    assert_eq!(st.state, "Committed");
    assert_eq!(env.hub_count(), (1, 1));
}

#[test]
fn a03_chunks_that_do_not_add_up_to_the_declared_content_are_discarded() {
    let env = Env::new();
    let dev = env.device("phone");
    let bytes = jpeg(9, 3000);
    let mut o = offer_for(&"d1".repeat(16), &bytes, None);
    o.content_hash = sha(b"something else of the same size");
    let mut s = dev.session();
    s.call(|c, t| c.offer(t, &o)).unwrap();
    let st = put(&mut s, &o.op_id, 0, bytes.clone()).unwrap();
    assert_eq!(
        (st.state.as_str(), st.missing.clone()),
        ("Receiving", vec![0])
    );
    assert_eq!(env.hub_count(), (0, 0));
    assert!(
        env.audit_kinds()
            .iter()
            .any(|(k, _)| k == "ingest.checksum-mismatch")
    );
}

#[test]
fn a_transfer_resumes_after_a_hub_restart() {
    let mut env = Env::new();
    let dev = env.device("laptop");
    let bytes = jpeg(5, 9 * 1024 * 1024);
    let op = "e1".repeat(16);
    {
        let mut s = dev.session();
        s.call(|c, t| c.offer(t, &offer_for(&op, &bytes, None)))
            .unwrap();
        put(&mut s, &op, 0, chunk(&bytes, 0)).unwrap();
    }
    env.restart();
    let mut s = dev.session();
    let st = s
        .call(|c, t| c.offer(t, &offer_for(&op, &bytes, None)))
        .unwrap();
    assert_eq!(st.missing, vec![1, 2], "chunk 0 survived the restart");
    put(&mut s, &op, 1, chunk(&bytes, 1)).unwrap();
    let st = put(&mut s, &op, 2, chunk(&bytes, 2)).unwrap();
    assert_eq!(st.state, "Committed");
    assert_eq!(env.hub_count(), (1, 1));
}

/// 02-A5.
#[test]
fn a05_a_device_past_its_offline_period_that_uploads_a_deleted_asset_is_not_accepted() {
    let env = Env::new();
    let mut dev = env.device("laptop");
    let a = dev.photo("IMG_1.jpg", 1, 2000);
    dev.sync().unwrap();
    let hub_asset = env.hub().assets().unwrap().0[0].asset_id.clone();

    // Deleted at the Hub while the Device is away for longer than its period (90 days).
    env.hub()
        .delete_now(&hub_asset, "local-admin:test")
        .unwrap();
    env.clock.advance(91 * DAY);
    dev.edit(&a, "IMG_1_edit.jpg", 2);
    let bytes = jpeg(2, 3000);

    // Without reconciling: the upload of the deleted asset, and any other upload, are refused.
    let before = env
        .hub()
        .read(|c| c.list_revisions(&hub_asset).unwrap().len());
    let mut s = dev.session();
    assert!(s.grant().reconcile_required);
    for (op, target) in [
        ("f1".repeat(16), Some(hub_asset.as_str())),
        ("f2".repeat(16), None),
    ] {
        match s.call(|c, t| c.offer(t, &offer_for(&op, &bytes, target))) {
            Err(LinkError::Refused {
                status: 409,
                reason: r,
            }) => assert_eq!(r, reason::RECONCILE_FIRST),
            other => panic!("{other:?}"),
        }
        assert!(
            env.hub()
                .read(|c| c.ingest_operation(&op).unwrap().is_none())
        );
    }
    assert_eq!(
        env.hub()
            .read(|c| c.list_revisions(&hub_asset).unwrap().len()),
        before
    );
    assert_eq!(env.hub_count().0, 1);
    let refused = env
        .audit_kinds()
        .iter()
        .filter(|(k, d)| k == "access.refused" && d.contains("reconcile-first"))
        .count();
    assert_eq!(refused, 2);
    // A checkpoint without the Tombstones does not end reconciliation.
    let head = s.call(|c, t| c.manifest(t, 0)).unwrap().head;
    assert!(
        s.call(|c, t| c.checkpoint(t, head))
            .unwrap()
            .reconcile_required
    );
    drop(s);

    // The engine reconciles first; the revision of the deleted asset becomes a conflict.
    let r = dev.sync().unwrap();
    assert!(r.progress.reconciled);
    assert_eq!(
        (r.progress.committed, r.progress.conflicts),
        (0, 1),
        "{r:?}"
    );
    assert_eq!(
        env.hub()
            .read(|c| c.list_revisions(&hub_asset).unwrap().len()),
        before
    );
    let conflicts = dev.lib.catalog().sync_conflicts().unwrap();
    assert_eq!(conflicts[0].asset_id, a);
    assert!(!env.hub().read(|c| {
        c.device_by_fingerprint(&dev.state.own_fingerprint().unwrap().unwrap().to_hex())
            .unwrap()
            .unwrap()
            .reconcile_required
    }));

    // The user chooses "send as a new asset": it arrives as a new asset with both revisions.
    dev.lib
        .catalog_mut()
        .resolve_sync_conflict(&a, ConflictChoice::SendAsNew)
        .unwrap();
    let r = dev.sync().unwrap();
    assert_eq!(r.progress.committed, 2, "{r:?}");
    assert_eq!(env.hub_count().0, 2);
    assert!(
        env.hub().read(|c| c.is_tombstoned(&hub_asset).unwrap()),
        "the Tombstone stays"
    );
}

#[test]
fn a_device_within_its_period_is_not_asked_to_reconcile_and_the_period_is_configurable() {
    let env = Env::new();
    let mut dev = env.device("laptop");
    dev.photo("IMG_1.jpg", 1, 2000);
    env.clock.advance(89 * DAY);
    let r = dev.sync().unwrap();
    assert!(!r.progress.reconciled);
    assert_eq!(r.progress.committed, 1);
    // The sync was completed now, so the period counts from here.
    env.clock.advance(89 * DAY);
    assert!(!dev.session().grant().reconcile_required);
    env.hub()
        .set_offline_period("desktop", 30 * DAY, "local-admin:test")
        .unwrap();
    assert!(
        dev.session().grant().reconcile_required,
        "shortening applies to time already elapsed"
    );
    assert_eq!(env.hub().offline_period("phone").unwrap(), 30 * DAY);
}

/// 02-A8.
#[test]
fn a08_hidden_and_vault_assets_are_absent_from_every_surface() {
    let env = Env::new();
    let mut dev = env.device("laptop");
    dev.photo("normal.jpg", 1, 2000);
    let hidden = dev.photo("hidden.jpg", 2, 2000);
    let vault = dev.photo("vault.jpg", 3, 2000);
    let cat = dev.lib.catalog_mut();
    cat.set_privacy(&hidden, Privacy::Hidden, "user", T0)
        .unwrap();
    cat.set_privacy(&vault, Privacy::Vault, "user", T0).unwrap();
    let r = dev.sync().unwrap();
    assert_eq!(r.progress.committed, 2, "Vault is not sent before K1");

    // The Vault bytes never reached the Hub.
    let vault_hash = dev
        .lib
        .catalog()
        .get_asset(&vault)
        .unwrap()
        .unwrap()
        .components[0]
        .0
        .clone();
    assert_eq!(env.hub_count(), (2, 2));
    env.hub().read(|c| {
        assert!(!c.list_stored_objects().unwrap().contains(&vault_hash));
    });
    // The Hidden asset is stored Hidden and is left out of the listing, the manifest and the
    // Tombstones; the browse listing of the Hub library leaves it out as well.
    let (list, left_out) = env.hub().assets().unwrap();
    assert_eq!((list.len(), left_out), (1, 1));
    assert_eq!(list[0].original_name, "normal.jpg");
    let hidden_at_hub = env
        .hub()
        .read(|c| c.changes_after(0, 100).unwrap())
        .into_iter()
        .map(|c| c.asset_id)
        .collect::<Vec<_>>();
    assert_eq!(hidden_at_hub, vec![list[0].asset_id.clone()]);
    let mut s = dev.session();
    let m = s.call(|c, t| c.manifest(t, 0)).unwrap();
    assert_eq!(m.entries.len(), 1);
    assert_eq!(m.entries[0].hub_asset_id, list[0].asset_id);
    let page = env.hub().read(|c| {
        c.browse_page(pme_catalog::Listing::Timeline, None, 100)
            .unwrap()
    });
    assert_eq!(page.rows.len(), 1);
    let admin = env
        .hub()
        .admin(&pme_hub::AdminRequest::Assets, "local-admin:uid=1");
    let shown = admin.result.to_string();
    assert!(
        shown.contains("normal.jpg")
            && !shown.contains("hidden.jpg")
            && !shown.contains("vault.jpg")
    );
    // On the Device, the timeline leaves both out (INV-005, tested for the read models in
    // pme_browse); the Device's own queue never offers the Vault asset.
    assert!(dev.lib.catalog().pending_sync_offers().unwrap().is_empty());
}

#[test]
fn trash_restore_and_delete_now_reach_the_device_through_the_manifest() {
    let env = Env::new();
    let mut dev = env.device("laptop");
    let a = dev.photo("IMG_1.jpg", 1, 2000);
    dev.sync().unwrap();
    let hub_asset = env.hub().assets().unwrap().0[0].asset_id.clone();
    env.hub().trash(&hub_asset, "local-admin:test").unwrap();
    dev.sync().unwrap();
    assert_eq!(
        dev.lib
            .catalog()
            .asset_sync_state(&a)
            .unwrap()
            .hub_state
            .as_deref(),
        Some("trashed")
    );
    // A revision for a trashed asset waits (it is not lost and not refused for good).
    dev.edit(&a, "IMG_1_edit.jpg", 2);
    let r = dev.sync().unwrap();
    assert_eq!((r.progress.committed, r.progress.failed), (0, 1));
    assert_eq!(r.failures[0].1, reason::ASSET_TRASHED);
    env.hub().restore(&hub_asset, "local-admin:test").unwrap();
    let r = dev.sync().unwrap();
    assert_eq!(r.progress.committed, 1);
    assert_eq!(
        dev.lib
            .catalog()
            .asset_sync_state(&a)
            .unwrap()
            .hub_state
            .as_deref(),
        Some("active")
    );
    env.hub()
        .delete_now(&hub_asset, "local-admin:test")
        .unwrap();
    dev.sync().unwrap();
    assert_eq!(
        dev.lib
            .catalog()
            .asset_sync_state(&a)
            .unwrap()
            .hub_state
            .as_deref(),
        Some("tombstoned")
    );
    assert!(env.hub().restore(&hub_asset, "local-admin:test").is_err());
}

#[test]
fn a_revoked_device_cannot_send() {
    let env = Env::new();
    let mut dev = env.device("laptop");
    dev.photo("IMG_1.jpg", 1, 2000);
    let fp = dev.state.own_fingerprint().unwrap().unwrap().to_hex();
    let id = env
        .hub()
        .read(|c| c.device_by_fingerprint(&fp).unwrap().unwrap().device_id);
    env.hub()
        .revoke(&id, pme_catalog::RevocationReason::Lost, "local-admin:test")
        .unwrap();
    assert!(matches!(dev.sync(), Err(LinkError::Revoked)));
    assert_eq!(env.hub_count(), (0, 0));
}

/// The Hub stopped after the Ingest_Receipt and before the commit: the next offer commits once.
#[test]
fn an_operation_left_staged_is_committed_on_the_next_offer() {
    let mut env = Env::new();
    let dev = env.device("laptop");
    let fp = dev.state.own_fingerprint().unwrap().unwrap().to_hex();
    let device_id = env
        .hub()
        .read(|c| c.device_by_fingerprint(&fp).unwrap().unwrap().device_id);
    let bytes = jpeg(4, 3000);
    let o = offer_for(&"b7".repeat(16), &bytes, None);
    let addr = env.addr();
    env.running = None;
    env.hub = None;
    {
        // What the Hub had recorded when it stopped: the receipt, no commit.
        let mut w =
            pme_catalog::CatalogWriter::open(&env.dir.join("hub").join("catalog.db")).unwrap();
        w.record_ingest_offer(&pme_catalog::NewIngestOffer {
            op_id: &o.op_id,
            device_id: &device_id,
            target_asset: None,
            content_hash: &o.content_hash,
            size: o.size,
            chunk_size: o.chunk_size,
            chunk_hashes: &o.chunk_hashes,
            original_name: &o.original_name,
            source_mtime_ns: o.source_mtime_ns,
            privacy: Privacy::Normal,
            now: T0,
        })
        .unwrap();
        w.mark_chunk_received(&o.op_id, 0).unwrap();
        w.stage_ingest(&o.op_id, "receipt-before-stop", T0).unwrap();
        std::fs::write(
            env.dir
                .join("hub")
                .join("ingest-staging")
                .join(format!("{}.part", o.op_id)),
            &bytes,
        )
        .unwrap();
    }
    env.start(&addr);
    assert_eq!(env.hub_count(), (0, 0));
    let mut s = dev.session();
    let st = s.call(|c, t| c.offer(t, &o)).unwrap();
    assert_eq!(st.state, "Committed");
    assert_eq!(st.receipt.unwrap().receipt_id, "receipt-before-stop");
    let again = s.call(|c, t| c.offer(t, &o)).unwrap();
    assert_eq!(again.hub_revision_id, st.hub_revision_id);
    assert_eq!(env.hub_count(), (1, 1));
}
