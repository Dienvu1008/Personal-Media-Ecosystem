//! Removal of everything the parser sandbox adds to a machine (task 25.K.1): the AppContainer
//! profile (registry mapping and its folder under `%LOCALAPPDATA%\Packages`) and, per library, the
//! `sandbox` folder holding the installed worker, whose access entry for the container goes with it.
//!
//! Nothing else is touched: not the Catalog, not the Originals, not the derived cache, not any
//! source file. The application must be closed first; a worker still running keeps its executable
//! in use and the removal fails without deleting anything else.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// File name of the installed worker on this platform.
pub const WORKER_FILE: &str = if cfg!(windows) {
    "pme_worker.exe"
} else {
    "pme_worker"
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SandboxRemoval {
    /// `sandbox` folders that were removed.
    pub folders_removed: Vec<PathBuf>,
    /// Libraries that had no `sandbox` folder.
    pub folders_absent: Vec<PathBuf>,
    /// False when no profile of that name existed.
    pub profile_removed: bool,
}

#[derive(Debug)]
pub enum RemovalError {
    /// The `sandbox` folder holds something the importer did not put there. Nothing was removed.
    UnexpectedContent(PathBuf),
    Io(PathBuf, io::Error),
    Profile(pme_sandbox::Error),
}

impl std::fmt::Display for RemovalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemovalError::UnexpectedContent(p) => {
                write!(
                    f,
                    "{} holds unexpected files; nothing was removed",
                    p.display()
                )
            }
            RemovalError::Io(p, e) => write!(f, "{}: {e}", p.display()),
            RemovalError::Profile(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for RemovalError {}

/// The folder must contain exactly `tool/<WORKER_FILE>` (or less) and nothing else.
fn check_contents(sandbox: &Path) -> Result<(), RemovalError> {
    let io = |e| RemovalError::Io(sandbox.to_path_buf(), e);
    for e in fs::read_dir(sandbox).map_err(io)? {
        let e = e.map_err(io)?;
        if e.file_name() != "tool" || !e.file_type().map_err(io)?.is_dir() {
            return Err(RemovalError::UnexpectedContent(sandbox.to_path_buf()));
        }
        for f in fs::read_dir(e.path()).map_err(io)? {
            let f = f.map_err(io)?;
            if f.file_name() != WORKER_FILE || !f.file_type().map_err(io)?.is_file() {
                return Err(RemovalError::UnexpectedContent(sandbox.to_path_buf()));
            }
        }
    }
    Ok(())
}

/// Removes the sandbox folder of every given library, then the AppContainer profile `profile`.
/// All folders are checked before any is removed. Running it twice is harmless.
pub fn remove_sandbox(
    libraries: &[PathBuf],
    profile: &str,
) -> Result<SandboxRemoval, RemovalError> {
    let mut out = SandboxRemoval::default();
    let mut present = Vec::new();
    for lib in libraries {
        let sb = lib.join("sandbox");
        match fs::symlink_metadata(&sb) {
            Ok(m) if m.is_dir() => {
                check_contents(&sb)?;
                present.push((lib.clone(), sb));
            }
            Ok(_) => return Err(RemovalError::UnexpectedContent(sb)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => out.folders_absent.push(lib.clone()),
            Err(e) => return Err(RemovalError::Io(sb, e)),
        }
    }
    for (lib, sb) in present {
        fs::remove_dir_all(&sb).map_err(|e| RemovalError::Io(sb.clone(), e))?;
        out.folders_removed.push(lib);
    }
    out.profile_removed =
        pme_sandbox::delete_profile_named(profile).map_err(RemovalError::Profile)?;
    Ok(out)
}
