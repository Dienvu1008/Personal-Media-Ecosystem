//! The binding's logic, free of flutter_rust_bridge so it can be tested with `cargo test`
//! (decision U8). One library session at a time. The `Importer`, which owns the single Catalog
//! writer, lives on one dedicated thread and is reached only through a channel (decision U4);
//! reads go through a separate read-only `pme_browse::Library`.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::thread::JoinHandle;

use pme_import::{FileOutcome, ImportOptions, Importer};

// ---- plain data crossing the binding (decision U3) --------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryInfo {
    pub path: String,
    /// Why metadata extraction is unavailable, when it is. Files are still imported.
    pub sandbox_problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportProgress {
    pub total: i64,
    pub done: i64,
    pub imported: i64,
    pub already_imported: i64,
    pub skipped_not_media: i64,
    pub failed: i64,
    pub unparseable: i64,
    pub unsupported: i64,
    /// True for the last event of a run.
    pub finished: bool,
    /// Only in the last event: (file name, reason) of every failed file, at most 100.
    pub failures: Vec<FailedFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedFile {
    pub file_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineItem {
    pub asset_id: String,
    /// `photo`, `raw photo`, `video` or `sidecar`.
    pub kind: String,
    pub file_name: String,
    pub size: i64,
    pub revisions: u32,
    pub captured_at: Option<String>,
    /// For example `from file time` or `from container`.
    pub captured_label: Option<String>,
    pub duration_ms: Option<i64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub metadata: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelinePage {
    pub items: Vec<TimelineItem>,
    pub next: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionInfo {
    pub revision_number: u32,
    pub is_original: bool,
    pub provenance: String,
    pub file_name: String,
    pub size: i64,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierInfo {
    pub tier: String,
    pub assets: i64,
    pub meeting_minimum: i64,
    pub below_minimum: i64,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataCount {
    pub status: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostureInfo {
    pub statements: Vec<String>,
    pub timeline_assets: i64,
    pub other_files: i64,
    pub not_shown: i64,
    pub stored_objects: i64,
    pub stored_bytes: i64,
    pub metadata: Vec<MetadataCount>,
    pub tiers: Vec<TierInfo>,
    pub without_verified_copy: i64,
    pub newest_verification: Option<String>,
    pub last_reconcile: Option<String>,
    pub audit_events: i64,
    pub audit_chain_ok: bool,
}

/// Progress of a send to the Hub (02.2). `finished` is set on the last event.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncProgressInfo {
    pub total: i64,
    pub done: i64,
    pub committed: i64,
    pub sent_bytes: i64,
    pub conflicts: i64,
    pub failed: i64,
    pub reconciled: bool,
    /// Protection_Receipts received and verified in this run (02.3).
    pub receipts: i64,
    pub finished: bool,
    /// Only in the last event: (file name, reason) of revisions not sent, at most 100.
    pub failures: Vec<FailedFile>,
}

/// Where one asset stands with the Hub, for the asset screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetHubState {
    pub privacy: String,
    pub revisions: u32,
    pub at_hub: u32,
    pub pending: u32,
    pub conflict: u32,
    pub local_only: u32,
    /// Revisions with a verified Protection_Receipt: Standard, Hub copy and interim backup
    /// copy, both verified (02.3, PR-3).
    pub protected: u32,
    /// Unix seconds of the newest of those receipts.
    pub protected_at: Option<i64>,
    /// `active`, `trashed` or `tombstoned` as last seen; `None` before the first send.
    pub hub_state: Option<String>,
}

/// An asset deleted at the Hub that still has revisions here: the user decides (S14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictInfo {
    pub asset_id: String,
    pub file_name: String,
    pub note: String,
}

// ---- the session --------------------------------------------------------------------------

type Reply<T> = Sender<Result<T, String>>;

enum Cmd {
    Import(
        PathBuf,
        Box<dyn FnMut(ImportProgress) + Send>,
        Reply<ImportProgress>,
    ),
    AddRevision(String, PathBuf, Reply<u32>),
    Sync(
        Box<dyn FnMut(SyncProgressInfo) + Send>,
        Reply<SyncProgressInfo>,
    ),
    SetPrivacy(String, pme_catalog::Privacy, Reply<()>),
    AssetState(String, Reply<AssetHubState>),
    Conflicts(Reply<Vec<ConflictInfo>>),
    Resolve(String, pme_catalog::ConflictChoice, Reply<u64>),
    Stop,
}

struct Session {
    path: PathBuf,
    tx: Sender<Cmd>,
    thread: Option<JoinHandle<()>>,
    reader: Mutex<pme_browse::Library>,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.tx.send(Cmd::Stop);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn slot() -> &'static Mutex<Option<Session>> {
    static SLOT: OnceLock<Mutex<Option<Session>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn lock() -> std::sync::MutexGuard<'static, Option<Session>> {
    slot().lock().unwrap_or_else(|p| p.into_inner())
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// The worker executable installed next to the application, if no other is given.
pub fn default_worker() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
        .join(pme_import::uninstall::WORKER_FILE)
}

fn writer_loop(mut imp: Importer, rx: Receiver<Cmd>) {
    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Stop => break,
            Cmd::Import(folder, sink, reply) => {
                let sink = std::sync::Arc::new(Mutex::new(sink));
                let per_file = sink.clone();
                imp.set_progress(Some(Box::new(move |p: &pme_import::Progress| {
                    let c = &p.counts;
                    let mut s = per_file.lock().unwrap_or_else(|e| e.into_inner());
                    s(ImportProgress {
                        total: p.total as i64,
                        done: p.done as i64,
                        imported: c.imported as i64,
                        already_imported: c.already_imported as i64,
                        skipped_not_media: c.skipped_not_media as i64,
                        failed: c.failed as i64,
                        unparseable: c.unparseable as i64,
                        unsupported: c.unsupported as i64,
                        finished: false,
                        failures: vec![],
                    });
                })));
                let result = imp.import_folder(&folder);
                imp.set_progress(None);
                let out = result.map_err(err).map(|r| {
                    let c = &r.counts;
                    let failures = r
                        .files
                        .iter()
                        .filter_map(|f| match &f.outcome {
                            FileOutcome::Failed { reason } => Some(FailedFile {
                                file_name: f
                                    .path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_default(),
                                reason: reason.clone(),
                            }),
                            _ => None,
                        })
                        .take(100)
                        .collect();
                    ImportProgress {
                        total: r.files.len() as i64,
                        done: r.files.len() as i64,
                        imported: c.imported as i64,
                        already_imported: c.already_imported as i64,
                        skipped_not_media: c.skipped_not_media as i64,
                        failed: c.failed as i64,
                        unparseable: c.unparseable as i64,
                        unsupported: c.unsupported as i64,
                        finished: true,
                        failures,
                    }
                });
                if let Ok(last) = out.as_ref() {
                    let mut s = sink.lock().unwrap_or_else(|e| e.into_inner());
                    s(last.clone());
                }
                let _ = reply.send(out);
            }
            Cmd::Sync(mut sink, reply) => {
                let dir = crate::hub::dir();
                let (cat, store) = imp.parts_mut();
                let r = pme_link::sync::run(&dir, cat, store, &mut |p| sink(progress_info(p, &[])))
                    .map(|rep| progress_info(&rep.progress, &rep.failures))
                    .map_err(err);
                if let Ok(last) = &r {
                    sink(last.clone());
                }
                let _ = reply.send(r);
            }
            Cmd::SetPrivacy(asset, privacy, reply) => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let r = imp
                    .catalog_mut()
                    .set_privacy(&asset, privacy, "user", now)
                    .map_err(err);
                let _ = reply.send(r);
            }
            Cmd::AssetState(asset, reply) => {
                let c = imp.catalog();
                let r = c.get_asset(&asset).map_err(err).and_then(|a| {
                    let a = a.ok_or("no such asset")?;
                    let s = c.asset_sync_state(&asset).map_err(err)?;
                    Ok(AssetHubState {
                        privacy: a.privacy.as_str().to_string(),
                        revisions: s.revisions,
                        at_hub: s.committed,
                        pending: s.pending,
                        conflict: s.conflict,
                        local_only: s.local_only,
                        protected: s.protected,
                        protected_at: s.protected_at,
                        hub_state: s.hub_state,
                    })
                });
                let _ = reply.send(r);
            }
            Cmd::Conflicts(reply) => {
                let r = imp.catalog().sync_conflicts().map_err(err).map(|v| {
                    v.into_iter()
                        .map(|c| ConflictInfo {
                            asset_id: c.asset_id,
                            file_name: c.original_name,
                            note: c.note,
                        })
                        .collect()
                });
                let _ = reply.send(r);
            }
            Cmd::Resolve(asset, choice, reply) => {
                let r = imp
                    .catalog_mut()
                    .resolve_sync_conflict(&asset, choice)
                    .map_err(err);
                let _ = reply.send(r);
            }
            Cmd::AddRevision(asset, path, reply) => {
                let r = imp
                    .add_revision(&asset, &path)
                    .map(|a| a.revision.revision_number)
                    .map_err(err);
                let _ = reply.send(r);
            }
        }
    }
}

/// Opens (creating when new) the library in `dir`, closing any open one first. `worker` is the
/// parser worker executable; `None` uses the one next to the application.
pub fn open_library(dir: &str, worker: Option<&str>) -> Result<LibraryInfo, String> {
    let mut guard = lock();
    *guard = None; // closes the previous session and its writer
    let path = PathBuf::from(dir);
    let worker = worker.map(PathBuf::from).unwrap_or_else(default_worker);
    let (tx, rx) = channel::<Cmd>();
    let (ready_tx, ready_rx) = channel::<Result<Option<String>, String>>();
    let lib = path.clone();
    let thread = std::thread::Builder::new()
        .name("pme-writer".into())
        .spawn(
            move || match Importer::open(&lib, &worker, ImportOptions::default()) {
                Ok(imp) => {
                    let _ = ready_tx.send(Ok(imp.sandbox_problem().map(str::to_string)));
                    writer_loop(imp, rx);
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e.to_string()));
                }
            },
        )
        .map_err(err)?;
    let sandbox_problem = match ready_rx.recv().map_err(err)? {
        Ok(p) => p,
        Err(e) => {
            let _ = thread.join();
            return Err(e);
        }
    };
    let reader = pme_browse::Library::open(&path).map_err(err)?;
    *guard = Some(Session {
        path: path.clone(),
        tx,
        thread: Some(thread),
        reader: Mutex::new(reader),
    });
    Ok(LibraryInfo {
        path: path.display().to_string(),
        sandbox_problem,
    })
}

/// Closes the open library, if any.
pub fn close_library() {
    *lock() = None;
}

fn send<T>(make: impl FnOnce(Reply<T>) -> Cmd) -> Result<T, String> {
    let (rtx, rrx) = channel();
    {
        let guard = lock();
        let s = guard.as_ref().ok_or("no library is open")?;
        s.tx.send(make(rtx))
            .map_err(|_| "the library was closed".to_string())?;
    }
    rrx.recv()
        .map_err(|_| "the library was closed".to_string())?
}

/// Imports a folder. `progress` is called after each file and once more at the end with
/// `finished` set; the final event is also the return value.
pub fn import_folder(
    folder: &str,
    progress: Box<dyn FnMut(ImportProgress) + Send>,
) -> Result<ImportProgress, String> {
    send(|r| Cmd::Import(PathBuf::from(folder), progress, r))
}

fn progress_info(
    p: &pme_link::sync::SyncProgress,
    failures: &[(String, String)],
) -> SyncProgressInfo {
    SyncProgressInfo {
        total: p.total as i64,
        done: p.done as i64,
        committed: p.committed as i64,
        sent_bytes: p.sent_bytes as i64,
        conflicts: p.conflicts as i64,
        failed: p.failed as i64,
        reconciled: p.reconciled,
        receipts: p.receipts as i64,
        finished: p.finished,
        failures: failures
            .iter()
            .take(100)
            .map(|(n, r)| FailedFile {
                file_name: n.clone(),
                reason: r.clone(),
            })
            .collect(),
    }
}

/// Sends the open library to the paired Hub (02.2). `progress` gets an event after each
/// revision and a last one with `finished`.
pub fn sync_to_hub(
    progress: Box<dyn FnMut(SyncProgressInfo) + Send>,
) -> Result<SyncProgressInfo, String> {
    send(|r| Cmd::Sync(progress, r))
}

/// Sets an asset Normal, Hidden or Vault in the open library. A Vault asset is not sent to the
/// Hub before K1; an asset already at the Hub keeps its class there (S9).
pub fn set_privacy(asset_id: &str, privacy: &str) -> Result<(), String> {
    let p =
        pme_catalog::Privacy::parse(privacy).ok_or("privacy must be Normal, Hidden or Vault")?;
    send(|r| Cmd::SetPrivacy(asset_id.to_string(), p, r))
}

pub fn asset_hub_state(asset_id: &str) -> Result<AssetHubState, String> {
    send(|r| Cmd::AssetState(asset_id.to_string(), r))
}

pub fn sync_conflicts() -> Result<Vec<ConflictInfo>, String> {
    send(Cmd::Conflicts)
}

/// `send_as_new`: send it again as a new asset; otherwise keep it only on this device.
pub fn resolve_conflict(asset_id: &str, send_as_new: bool) -> Result<u64, String> {
    let choice = if send_as_new {
        pme_catalog::ConflictChoice::SendAsNew
    } else {
        pme_catalog::ConflictChoice::KeepLocal
    };
    send(|r| Cmd::Resolve(asset_id.to_string(), choice, r))
}

pub fn add_revision(asset_id: &str, file: &str) -> Result<u32, String> {
    send(|r| Cmd::AddRevision(asset_id.to_string(), PathBuf::from(file), r))
}

fn with_reader<T>(f: impl FnOnce(&pme_browse::Library) -> Result<T, String>) -> Result<T, String> {
    let guard = lock();
    let s = guard.as_ref().ok_or("no library is open")?;
    let r = s.reader.lock().unwrap_or_else(|p| p.into_inner());
    f(&r)
}

pub fn library_path() -> Option<String> {
    lock().as_ref().map(|s| s.path.display().to_string())
}

pub fn timeline(cursor: Option<&str>, limit: u32) -> Result<TimelinePage, String> {
    with_reader(|lib| {
        let p = lib.timeline(cursor, limit).map_err(err)?;
        Ok(TimelinePage {
            items: p
                .items
                .into_iter()
                .map(|i| TimelineItem {
                    asset_id: i.asset_id,
                    kind: match i.kind {
                        pme_browse::Kind::Photo => "photo",
                        pme_browse::Kind::RawPhoto => "raw photo",
                        pme_browse::Kind::Video => "video",
                        pme_browse::Kind::Sidecar => "sidecar",
                    }
                    .to_string(),
                    file_name: i.file_name,
                    size: i.size as i64,
                    revisions: i.revisions,
                    captured_label: i.captured.as_ref().map(|c| c.label.text().to_string()),
                    captured_at: i.captured.map(|c| c.at),
                    duration_ms: i.duration_ms.map(|d| d as i64),
                    width: i.width,
                    height: i.height,
                    metadata: i.metadata.map(|m| m.as_str().to_string()),
                })
                .collect(),
            next: p.next,
        })
    })
}

pub fn revisions(asset_id: &str) -> Result<Vec<RevisionInfo>, String> {
    with_reader(|lib| {
        Ok(lib
            .revisions(asset_id)
            .map_err(err)?
            .into_iter()
            .map(|r| RevisionInfo {
                revision_number: r.revision_number,
                is_original: r.is_original,
                provenance: r.provenance.as_str().to_string(),
                file_name: r.original_name,
                size: r.size as i64,
                content_hash: r.content_hash.as_str().to_string(),
            })
            .collect())
    })
}

pub fn posture() -> Result<PostureInfo, String> {
    with_reader(|lib| {
        let p = lib.posture().map_err(err)?;
        Ok(PostureInfo {
            statements: p.statements.iter().map(|s| s.text().to_string()).collect(),
            timeline_assets: p.timeline_assets as i64,
            other_files: p.other_files as i64,
            not_shown: p.not_shown as i64,
            stored_objects: p.stored_objects as i64,
            stored_bytes: p.stored_bytes as i64,
            metadata: p
                .metadata
                .iter()
                .map(|(s, n)| MetadataCount {
                    status: s.as_str().to_string(),
                    count: *n as i64,
                })
                .collect(),
            tiers: p
                .tiers
                .iter()
                .map(|t| TierInfo {
                    tier: t.tier.as_str().to_string(),
                    assets: t.assets as i64,
                    meeting_minimum: t.meeting_minimum as i64,
                    below_minimum: t.below_minimum as i64,
                    reasons: t.reasons.iter().map(|r| r.text().to_string()).collect(),
                })
                .collect(),
            without_verified_copy: p.without_verified_copy as i64,
            newest_verification: p.newest_verification,
            last_reconcile: p.last_reconcile.map(|(at, _)| at),
            audit_events: p.audit_events as i64,
            audit_chain_ok: p.audit_chain_ok,
        })
    })
}
