use crate::model::{ReplicaState, SchemaVersion};

#[derive(Debug)]
pub enum Error {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    /// Another writer holds the Catalog. Only one process owns writes (single-writer rule).
    AlreadyOpen,
    /// The file is a database, but not a Catalog this software created. It is left untouched.
    NotACatalog,
    /// The Catalog was written by a newer or incompatible schema version. It is left untouched.
    UnsupportedSchema {
        found: String,
        supported: SchemaVersion,
    },
    /// The catalog is an older MINOR version. The writer upgrades it; a reader cannot.
    NeedsMigration {
        found: String,
    },
    /// An import commit that breaks a rule of the commit gate.
    Invalid(&'static str),
    InvalidHash(String),
    EmptyComponents,
    SizeConflict {
        hash: String,
        existing: u64,
        given: u64,
    },
    InvalidTransition {
        from: ReplicaState,
        to: ReplicaState,
    },
    /// HEALTHY needs a verification time (INV-013).
    VerificationRequired,
    NotFound,
}

pub type Result<T> = std::result::Result<T, Error>;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Sqlite(e) => write!(f, "catalog database error: {e}"),
            Error::Io(e) => write!(f, "catalog I/O error: {e}"),
            Error::AlreadyOpen => write!(f, "the catalog is already open for writing"),
            Error::NotACatalog => write!(f, "the file is not a catalog"),
            Error::UnsupportedSchema { found, supported } => {
                write!(
                    f,
                    "catalog schema {found} is not supported (this software writes {supported})"
                )
            }
            Error::NeedsMigration { found } => {
                write!(
                    f,
                    "catalog schema {found} must be upgraded by the writer first"
                )
            }
            Error::Invalid(why) => write!(f, "invalid import commit: {why}"),
            Error::InvalidHash(h) => write!(f, "invalid content hash: {h:?}"),
            Error::EmptyComponents => write!(f, "an original needs at least one component"),
            Error::SizeConflict {
                hash,
                existing,
                given,
            } => write!(
                f,
                "object {hash} is already stored with size {existing}, not {given}"
            ),
            Error::InvalidTransition { from, to } => {
                write!(
                    f,
                    "invalid replica transition {} -> {}",
                    from.as_str(),
                    to.as_str()
                )
            }
            Error::VerificationRequired => write!(f, "HEALTHY requires a verification time"),
            Error::NotFound => write!(f, "not found"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Error {
        Error::Sqlite(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}
