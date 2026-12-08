use crate::classify::{self, Kind, Reader};
use crate::discover::{self, Found, rfc3339_from_unix};
use crate::protocol;
use pme_catalog::{
    CatalogWriter, ContentHash, ImportCommit, MetadataStatus, NewComponent, NewMetadata,
    NewOriginal, NewRevision, NewSource, RevisionCommitted, Tier, TimeSource, json_string,
};
use pme_sandbox::{Container, Limits, Outcome, Spec};
use pme_storage::{OriginalObjects, OriginalStore, PutOutcome, VerifyResult};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static RUN_SEQ: AtomicU64 = AtomicU64::new(0);

const REPLICA_LOCATION: &str = "local-primary";
/// Name of the AppContainer profile used by the parser worker unless `ImportOptions` says otherwise.
pub const CONTAINER_NAME: &str = "pme.phase01.parser";
const EXTRACTOR_MP4: &str = "b1-mp4/0.1";
const EXTRACTOR_FILE_TIME: &str = "file-time";

#[derive(Debug)]
pub enum Error {
    Catalog(pme_catalog::Error),
    Storage(pme_storage::Error),
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Catalog(e) => write!(f, "{e}"),
            Error::Storage(e) => write!(f, "{e}"),
            Error::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<pme_catalog::Error> for Error {
    fn from(e: pme_catalog::Error) -> Error {
        Error::Catalog(e)
    }
}
impl From<pme_storage::Error> for Error {
    fn from(e: pme_storage::Error) -> Error {
        Error::Storage(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

#[derive(Debug, Clone)]
pub struct ImportOptions {
    /// Protection_Tier given to every new asset. Phase 01 uses Standard (decision H3).
    pub tier: Tier,
    /// Hash every file again even when its path, size and modified time are already recorded.
    pub deep_check: bool,
    /// When false, nothing is parsed: bytes are stored and cataloged with file time only.
    pub parse_metadata: bool,
    pub limits: Limits,
    pub worker_wall: Duration,
    /// AppContainer profile name. Tests use their own so they cannot disturb each other.
    pub sandbox_profile: String,
}

impl Default for ImportOptions {
    fn default() -> Self {
        ImportOptions {
            tier: Tier::Standard,
            deep_check: false,
            parse_metadata: true,
            limits: Limits::DEFAULT,
            worker_wall: Duration::from_secs(30),
            sandbox_profile: CONTAINER_NAME.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileOutcome {
    Imported {
        asset_id: String,
        hash: ContentHash,
        size: u64,
        metadata: MetadataStatus,
        reason: Option<String>,
    },
    /// The same path with the same bytes was imported before.
    AlreadyImported {
        asset_id: String,
    },
    SkippedNotMedia,
    /// This file was not imported. Nothing was changed for it; a later run tries again.
    Failed {
        reason: String,
    },
}

/// Result of `Importer::add_revision`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionAdded {
    pub revision: RevisionCommitted,
    pub hash: ContentHash,
    pub metadata: MetadataStatus,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReport {
    pub path: PathBuf,
    pub outcome: FileOutcome,
    /// Wall time spent on this file, from the first read to the commit (or the failure).
    pub elapsed: Duration,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts {
    pub imported: u64,
    pub already_imported: u64,
    pub skipped_not_media: u64,
    pub failed: u64,
    pub extracted: u64,
    pub unparseable: u64,
    pub unsupported: u64,
    pub bytes_stored: u64,
}

#[derive(Debug, Clone)]
pub struct ImportReport {
    pub run_id: String,
    pub folder: PathBuf,
    pub files: Vec<FileReport>,
    /// Links, junctions and unreadable entries found during discovery.
    pub skipped_entries: Vec<(PathBuf, String)>,
    pub counts: Counts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reconciliation {
    /// Objects in the store that no Catalog row refers to (for example after a crash).
    pub orphan_objects: Vec<ContentHash>,
    /// Catalog objects whose file is not in the store.
    pub missing_objects: Vec<ContentHash>,
    /// Entries in the object tree that are not objects.
    pub foreign_entries: Vec<PathBuf>,
    /// Interrupted Put files in staging.
    pub staging_leftovers: usize,
}

struct Sandbox {
    container: Container,
    exe: PathBuf,
    dir: PathBuf,
}

/// Owns the single Catalog writer and the Original store of one library.
pub struct Importer {
    catalog: CatalogWriter,
    store: OriginalStore,
    /// `Err` holds why parsing is unavailable. Files are still preserved; they just get file time.
    sandbox: std::result::Result<Sandbox, String>,
    options: ImportOptions,
    progress: Option<ProgressFn>,
}

/// Progress of a running import, reported after each file (decision U5 of ui-shell-v1.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// Files found for this run.
    pub total: u64,
    /// Files handled so far, in any outcome.
    pub done: u64,
    pub counts: Counts,
}

/// Called after each file. It runs on the importing thread and must return quickly.
pub type ProgressFn = Box<dyn FnMut(&Progress) + Send>;

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn deploy_worker(
    library: &Path,
    worker_source: &Path,
    profile: &str,
) -> std::result::Result<Sandbox, String> {
    let dir = library.join("sandbox").join("tool");
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create tool folder: {e}"))?;
    let exe = dir.join(crate::uninstall::WORKER_FILE);
    let same = match (fs::metadata(worker_source), fs::metadata(&exe)) {
        (Ok(a), Ok(b)) => a.len() == b.len() && fs::read(worker_source).ok() == fs::read(&exe).ok(),
        _ => false,
    };
    if !same {
        fs::copy(worker_source, &exe).map_err(|e| format!("cannot install worker: {e}"))?;
    }
    let container = Container::ensure(profile).map_err(|e| e.to_string())?;
    container
        .grant_read_execute(&dir)
        .map_err(|e| e.to_string())?;
    Ok(Sandbox {
        container,
        exe,
        dir,
    })
}

impl Importer {
    /// Opens (creating when new) the library at `library`: `catalog.db`, `originals/` and
    /// `sandbox/tool/`. `worker_source` is the `pme_worker` executable to install in the sandbox.
    pub fn open(library: &Path, worker_source: &Path, options: ImportOptions) -> Result<Importer> {
        fs::create_dir_all(library)?;
        let catalog = CatalogWriter::open(&library.join("catalog.db"))?;
        let store = OriginalStore::open(&library.join("originals"))?;
        let sandbox = deploy_worker(library, worker_source, &options.sandbox_profile);
        Ok(Importer {
            catalog,
            store,
            sandbox,
            options,
            progress: None,
        })
    }

    /// Sets or clears the progress callback used by later imports.
    pub fn set_progress(&mut self, progress: Option<ProgressFn>) {
        self.progress = progress;
    }

    /// Read access to the Catalog (the writer type also carries the read methods).
    pub fn catalog(&self) -> &CatalogWriter {
        &self.catalog
    }

    pub fn store(&self) -> &OriginalStore {
        &self.store
    }

    /// Why metadata extraction is unavailable, if it is.
    pub fn sandbox_problem(&self) -> Option<&str> {
        self.sandbox.as_ref().err().map(String::as_str)
    }

    fn report_progress(&mut self, total: u64, done: u64, counts: &Counts) {
        if let Some(f) = self.progress.as_mut() {
            f(&Progress {
                total,
                done,
                counts: counts.clone(),
            });
        }
    }

    /// Imports every media file below `folder`. The folder is only read. A problem with one file is
    /// recorded for that file and the run continues (decision H9).
    pub fn import_folder(&mut self, folder: &Path) -> Result<ImportReport> {
        let run_id = format!(
            "run-{}-{}",
            now_ms(),
            RUN_SEQ.fetch_add(1, Ordering::SeqCst)
        );
        let found = discover::discover(folder)?;
        self.run_import(run_id, folder, found.files, found.skipped)
    }

    /// Imports exactly the given files, for example a selection made by the user. Each path must be
    /// a regular file; anything else is reported as a skipped entry. `label` names the selection in
    /// the report and the audit log. Files are only read.
    pub fn import_files(&mut self, label: &Path, files: &[PathBuf]) -> Result<ImportReport> {
        let run_id = format!(
            "run-{}-{}",
            now_ms(),
            RUN_SEQ.fetch_add(1, Ordering::SeqCst)
        );
        let mut found = Vec::new();
        let mut skipped = Vec::new();
        for f in files {
            match discover::stat_file(f) {
                Ok(x) => found.push(x),
                Err(e) => skipped.push((f.clone(), e.to_string())),
            }
        }
        self.run_import(run_id, label, found, skipped)
    }

    fn run_import(
        &mut self,
        run_id: String,
        label: &Path,
        files: Vec<Found>,
        skipped: Vec<(PathBuf, String)>,
    ) -> Result<ImportReport> {
        self.catalog.append_audit(
            "import.started",
            &run_id,
            &format!(
                "{{\"folder\":{},\"files\":{},\"deep_check\":{}}}",
                json_string(&label.display().to_string()),
                files.len(),
                self.options.deep_check
            ),
        )?;
        let mut report = ImportReport {
            run_id: run_id.clone(),
            folder: label.to_path_buf(),
            files: Vec::new(),
            skipped_entries: skipped,
            counts: Counts::default(),
        };
        let total = files.len() as u64;
        self.report_progress(total, 0, &report.counts);
        for file in &files {
            let started = std::time::Instant::now();
            let outcome = match self.import_one(file, &run_id) {
                Ok(o) => o,
                Err(reason) => {
                    self.catalog.append_audit(
                        "import.file-failed",
                        &run_id,
                        &format!(
                            "{{\"path\":{},\"reason\":{}}}",
                            json_string(&file.path.display().to_string()),
                            json_string(&reason)
                        ),
                    )?;
                    FileOutcome::Failed { reason }
                }
            };
            tally(&mut report.counts, &outcome);
            report.files.push(FileReport {
                path: file.path.clone(),
                outcome,
                elapsed: started.elapsed(),
            });
            self.report_progress(total, report.files.len() as u64, &report.counts);
        }
        let c = &report.counts;
        self.catalog.append_audit(
            "import.finished",
            &run_id,
            &format!(
                "{{\"imported\":{},\"already_imported\":{},\"skipped_not_media\":{},\"failed\":{},\"unparseable\":{},\"unsupported\":{},\"skipped_entries\":{}}}",
                c.imported,
                c.already_imported,
                c.skipped_not_media,
                c.failed,
                c.unparseable,
                c.unsupported,
                report.skipped_entries.len()
            ),
        )?;
        Ok(report)
    }

    fn import_one(
        &mut self,
        file: &Found,
        run_id: &str,
    ) -> std::result::Result<FileOutcome, String> {
        let cls = classify::classify(&file.path);
        if cls.kind == Kind::NotMedia {
            return Ok(FileOutcome::SkippedNotMedia);
        }
        let path_text = file.path.display().to_string();

        // Re-import shortcut: same path, size and modified time as a recorded source.
        if !self.options.deep_check
            && let Some(m) = self
                .catalog
                .find_unchanged_source(&path_text, file.size, file.mtime_ns)
                .map_err(|e| e.to_string())?
        {
            return Ok(FileOutcome::AlreadyImported {
                asset_id: m.asset_id,
            });
        }

        let put = self.store_verified(file)?;
        if let Some(m) = self
            .catalog
            .find_source_by_hash(&path_text, &put.hash)
            .map_err(|e| e.to_string())?
        {
            return Ok(FileOutcome::AlreadyImported {
                asset_id: m.asset_id,
            });
        }

        let (meta, container_time) = self.extract_metadata(&cls, &put.hash);
        let (captured, source) = match container_time {
            Some(unix) => (rfc3339_from_unix(unix as i64), TimeSource::Container),
            None => (
                rfc3339_from_unix(file.mtime_ns.div_euclid(1_000_000_000)),
                TimeSource::FileTime,
            ),
        };
        let mut original = NewOriginal::new(
            self.options.tier,
            vec![NewComponent {
                content_hash: put.hash.clone(),
                size: put.size,
                role: cls.role,
                original_name: file
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
            }],
        );
        original.captured = Some((captured, source));
        let status = meta.status;
        let reason = meta.reason.clone();
        let committed = self
            .catalog
            .commit_import(&ImportCommit {
                original,
                source: NewSource {
                    path: path_text,
                    size: file.size,
                    mtime_ns: file.mtime_ns,
                },
                metadata: meta,
                replica_location: REPLICA_LOCATION.to_string(),
                run_id: run_id.to_string(),
            })
            .map_err(|e| format!("could not record the file in the catalog: {e}"))?;
        Ok(FileOutcome::Imported {
            asset_id: committed.asset_id,
            hash: put.hash,
            size: put.size,
            metadata: status,
            reason,
        })
    }

    /// Puts the file into the write-once store (read-only from the source), checks that the source
    /// did not change while it was read, and verifies an object that already existed.
    fn store_verified(&self, file: &Found) -> std::result::Result<pme_storage::Put, String> {
        // Store the bytes. The source is opened read-only and never changed.
        let put = self
            .store
            .put_file(&file.path, None)
            .map_err(|e| format!("could not store the file: {e}"))?;
        // A source that changed while it was being read gives no trustworthy snapshot.
        let after =
            fs::metadata(&file.path).map_err(|e| format!("could not re-read the file: {e}"))?;
        let after_mtime = discover::mtime_ns(&after).map_err(|e| e.to_string())?;
        if after.len() != file.size || after_mtime != file.mtime_ns || put.size != file.size {
            return Err("the file changed while it was being imported; try again".into());
        }
        if put.outcome == PutOutcome::AlreadyPresent {
            match self.store.verify(&put.hash) {
                Ok(VerifyResult::Match) => {}
                Ok(other) => {
                    return Err(format!(
                        "an object with these bytes exists but is damaged: {other:?}"
                    ));
                }
                Err(e) => return Err(format!("could not verify the existing object: {e}")),
            }
        }
        Ok(put)
    }

    /// Adds an edited or exported file as the next revision of an existing asset (decision V6 of
    /// revisions-v1.md). The file is only read. Metadata is extracted in the sandbox as for an
    /// import. The asset keeps the capture time of its Original unless the container of the new
    /// file supplies one.
    pub fn add_revision(&mut self, asset_id: &str, path: &Path) -> Result<RevisionAdded> {
        let invalid = |why: &'static str| Error::Catalog(pme_catalog::Error::Invalid(why));
        let file = discover::stat_file(path)?;
        let cls = classify::classify(&file.path);
        if cls.kind == Kind::NotMedia {
            return Err(invalid("not a media file"));
        }
        let put = self
            .store_verified(&file)
            .map_err(|e| Error::Io(std::io::Error::other(e)))?;
        let path_text = file.path.display().to_string();
        if self
            .catalog
            .find_source_by_hash(&path_text, &put.hash)?
            .is_some()
        {
            return Err(invalid("this file is already in the library"));
        }
        let (meta, container_time) = self.extract_metadata(&cls, &put.hash);
        let status = meta.status;
        let run_id = format!(
            "run-{}-{}",
            now_ms(),
            RUN_SEQ.fetch_add(1, Ordering::SeqCst)
        );
        let revision = self.catalog.commit_revision(&NewRevision {
            asset_id: asset_id.to_string(),
            component: NewComponent {
                content_hash: put.hash.clone(),
                size: put.size,
                role: cls.role,
                original_name: file
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
            },
            captured: container_time
                .map(|unix| (rfc3339_from_unix(unix as i64), TimeSource::Container)),
            source: NewSource {
                path: path_text,
                size: file.size,
                mtime_ns: file.mtime_ns,
            },
            metadata: meta,
            replica_location: REPLICA_LOCATION.to_string(),
            run_id,
        })?;
        Ok(RevisionAdded {
            revision,
            hash: put.hash,
            metadata: status,
        })
    }
    /// The Catalog writer and the store together, for the Device sync engine, which records offers
    /// while it reads stored objects.
    pub fn parts_mut(&mut self) -> (&mut CatalogWriter, &OriginalStore) {
        (&mut self.catalog, &self.store)
    }

    /// Write access to the Catalog for the Hub's registry and sync records. The import pipeline
    /// itself never goes through this.
    pub fn catalog_mut(&mut self) -> &mut CatalogWriter {
        &mut self.catalog
    }

    /// The Hub's ingest commit (phase-02-2-sync-proposal.md S7): a staged, verified file of a
    /// Staged ingest operation goes through the same steps as an imported file (store by content
    /// hash, metadata read in the sandboxed worker) and is committed as a new asset or as the
    /// next revision of the operation's target asset, together with the operation outcome.
    pub fn ingest_staged(
        &mut self,
        staged: &Path,
        op: &pme_catalog::IngestRecord,
        now: i64,
    ) -> Result<RevisionCommitted> {
        let invalid = |why: &'static str| Error::Catalog(pme_catalog::Error::Invalid(why));
        let cls = classify::classify(Path::new(&op.original_name));
        if cls.kind == Kind::NotMedia {
            return Err(invalid("not a media file"));
        }
        let expected = ContentHash::parse(&op.content_hash)?;
        let put = self.store.put_file(staged, Some(&expected))?;
        if put.size != op.size {
            return Err(invalid("the staged file has another size than the offer"));
        }
        if put.outcome == PutOutcome::AlreadyPresent
            && self.store.verify(&put.hash)? != VerifyResult::Match
        {
            return Err(invalid("an object with these bytes exists but is damaged"));
        }
        let (meta, container_time) = self.extract_metadata(&cls, &put.hash);
        let captured = match (container_time, &op.target_asset) {
            (Some(unix), _) => Some((rfc3339_from_unix(unix as i64), TimeSource::Container)),
            // An Original without container time gets the file time the Device reported.
            (None, None) => Some((
                rfc3339_from_unix(op.source_mtime_ns.div_euclid(1_000_000_000)),
                TimeSource::FileTime,
            )),
            (None, Some(_)) => None,
        };
        let committed = self.catalog.commit_ingest(&pme_catalog::IngestCommit {
            op_id: &op.op_id,
            component: NewComponent {
                content_hash: put.hash,
                size: put.size,
                role: cls.role,
                original_name: op.original_name.clone(),
            },
            captured,
            metadata: meta,
            tier: self.options.tier,
            replica_location: REPLICA_LOCATION,
            now,
        })?;
        Ok(committed)
    }

    /// Returns the metadata to record and, when the container supplied one, its creation time.
    fn extract_metadata(
        &self,
        cls: &classify::Classification,
        hash: &ContentHash,
    ) -> (NewMetadata, Option<u64>) {
        let file_time_only = |reason: Option<String>, status: MetadataStatus| NewMetadata {
            status,
            reason,
            extractor: EXTRACTOR_FILE_TIME.to_string(),
            duration_ms: None,
            width: None,
            height: None,
        };
        // Look at the stored copy, never at the source.
        let mut head = [0u8; 32];
        let n = self
            .store
            .open(hash)
            .and_then(|mut f| f.read(&mut head).map_err(Into::into))
            .unwrap_or(0);
        if classify::signature_matches(&cls.extension, &head[..n]) == Some(false) {
            return (
                file_time_only(
                    Some(format!(
                        "content does not match the .{} extension",
                        cls.extension
                    )),
                    MetadataStatus::Unsupported,
                ),
                None,
            );
        }
        if cls.reader != Reader::Mp4Family {
            return (file_time_only(None, MetadataStatus::FileTimeOnly), None);
        }
        if !self.options.parse_metadata {
            return (
                file_time_only(
                    Some("metadata extraction is switched off".into()),
                    MetadataStatus::FileTimeOnly,
                ),
                None,
            );
        }
        match self.run_mp4_worker(hash) {
            Ok(m) => (
                NewMetadata {
                    status: MetadataStatus::Extracted,
                    reason: None,
                    extractor: EXTRACTOR_MP4.to_string(),
                    duration_ms: m.duration_ms,
                    width: m.width,
                    height: m.height,
                },
                m.creation_unix,
            ),
            Err(reason) => (
                file_time_only(Some(reason), MetadataStatus::Unparseable),
                None,
            ),
        }
    }

    fn run_mp4_worker(
        &self,
        hash: &ContentHash,
    ) -> std::result::Result<protocol::WorkerMeta, String> {
        // Parsing never happens in this process. Without a working sandbox nothing is parsed.
        let sb = self
            .sandbox
            .as_ref()
            .map_err(|e| format!("sandbox unavailable: {e}"))?;
        let input = self
            .store
            .open(hash)
            .map_err(|e| format!("cannot open the stored object: {e}"))?;
        let run = pme_sandbox::run(&Spec {
            exe: &sb.exe,
            args: vec!["mp4".to_string()],
            cwd: &sb.dir,
            container: &sb.container,
            limits: self.options.limits,
            input: Some(&input),
            wall: self.options.worker_wall,
            max_output: protocol::MAX_LINE,
        })
        .map_err(|e| format!("worker could not be started: {e}"))?;
        match run.outcome {
            Outcome::Exited { code: 0, stdout } => {
                protocol::parse_line(&stdout).map_err(|e| format!("worker output rejected: {e}"))
            }
            Outcome::Exited { code: 3, .. } => Err("the MP4 reader rejected the file".into()),
            Outcome::Exited { code, .. } => Err(format!("worker failed (exit code {code})")),
            Outcome::TimedOut => Err("worker timed out".into()),
            Outcome::OutputTooLarge => Err("worker output was too large".into()),
        }
    }

    /// Compares the object store with the Catalog and records what it finds in the audit log
    /// (decision H10). It reports and records only: nothing is deleted, moved or repaired.
    pub fn reconcile(&mut self) -> Result<Reconciliation> {
        let listed = self.store.enumerate()?;
        let in_catalog = self.catalog.list_stored_objects()?;
        let on_disk: std::collections::HashSet<&ContentHash> = listed.objects.iter().collect();
        let known: std::collections::HashSet<&ContentHash> = in_catalog.iter().collect();
        let orphan_objects: Vec<ContentHash> = listed
            .objects
            .iter()
            .filter(|h| !known.contains(h))
            .cloned()
            .collect();
        let missing_objects: Vec<ContentHash> = in_catalog
            .iter()
            .filter(|h| !on_disk.contains(h))
            .cloned()
            .collect();
        let r = Reconciliation {
            orphan_objects,
            missing_objects,
            foreign_entries: listed.foreign,
            staging_leftovers: self.store.list_staging()?.len(),
        };
        self.catalog.append_audit(
            "reconcile.report",
            "library",
            &format!(
                "{{\"orphan_objects\":{},\"missing_objects\":{},\"foreign_entries\":{},\"staging_leftovers\":{}}}",
                r.orphan_objects.len(),
                r.missing_objects.len(),
                r.foreign_entries.len(),
                r.staging_leftovers
            ),
        )?;
        for h in &r.orphan_objects {
            self.catalog
                .append_audit("orphan-detected", h.as_str(), "{}")?;
        }
        for h in &r.missing_objects {
            self.catalog
                .append_audit("object-missing", h.as_str(), "{}")?;
        }
        Ok(r)
    }
}

fn tally(c: &mut Counts, o: &FileOutcome) {
    match o {
        FileOutcome::Imported { metadata, size, .. } => {
            c.imported += 1;
            c.bytes_stored += size;
            match metadata {
                MetadataStatus::Extracted => c.extracted += 1,
                MetadataStatus::Unparseable => c.unparseable += 1,
                MetadataStatus::Unsupported => c.unsupported += 1,
                MetadataStatus::FileTimeOnly => {}
            }
        }
        FileOutcome::AlreadyImported { .. } => c.already_imported += 1,
        FileOutcome::SkippedNotMedia => c.skipped_not_media += 1,
        FileOutcome::Failed { .. } => c.failed += 1,
    }
}
