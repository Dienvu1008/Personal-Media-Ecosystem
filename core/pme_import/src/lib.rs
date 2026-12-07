//! Phase 01 import pipeline (task 25.H). Design decisions H1 to H14 are in
//! docs/12-roadmap/import-pipeline-v1.md.
//!
//! This library never parses media. Metadata extraction runs in the sandbox worker
//! (`pme_worker`), which receives a read-only handle to the stored Original and returns one
//! validated line of text.
#![cfg(any(windows, target_os = "linux"))]

pub mod classify;
pub mod discover;
mod importer;
pub mod protocol;
pub mod uninstall;

pub use importer::{
    CONTAINER_NAME, Counts, Error, FileOutcome, FileReport, ImportOptions, ImportReport, Importer,
    Progress, ProgressFn, Reconciliation, Result, RevisionAdded,
};
pub use uninstall::{RemovalError, SandboxRemoval, remove_sandbox};
