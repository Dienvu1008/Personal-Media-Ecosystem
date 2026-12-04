//! Folder discovery. Read-only: it lists and stats, and opens nothing for writing.
//! Links and junctions are not followed, so a loop or a link out of the folder cannot pull in
//! files the user did not choose.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Absolute path.
    pub path: PathBuf,
    pub size: u64,
    /// Modified time in nanoseconds since the Unix epoch (negative before it).
    pub mtime_ns: i64,
}

#[derive(Debug, Default)]
pub struct Discovery {
    /// Regular files, sorted by path for a deterministic order.
    pub files: Vec<Found>,
    /// Links, junctions and entries that could not be read, with the reason.
    pub skipped: Vec<(PathBuf, String)>,
}

pub fn mtime_ns(m: &fs::Metadata) -> io::Result<i64> {
    let t = m.modified()?;
    Ok(match t.duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_nanos()).unwrap_or(i64::MAX),
        Err(e) => -i64::try_from(e.duration().as_nanos()).unwrap_or(i64::MAX),
    })
}

pub fn discover(root: &Path) -> io::Result<Discovery> {
    let root = std::path::absolute(root)?;
    if !fs::metadata(&root)?.is_dir() {
        return Err(io::Error::new(io::ErrorKind::NotADirectory, "not a folder"));
    }
    let mut out = Discovery::default();
    walk(&root, &mut out);
    out.files.sort_by(|a, b| a.path.cmp(&b.path));
    out.skipped.sort();
    Ok(out)
}

fn walk(dir: &Path, out: &mut Discovery) {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            out.skipped
                .push((dir.to_path_buf(), format!("cannot list folder: {e}")));
            return;
        }
    };
    for entry in rd {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                out.skipped
                    .push((dir.to_path_buf(), format!("cannot read entry: {e}")));
                continue;
            }
        };
        let path = entry.path();
        let ft = match entry.file_type() {
            Ok(t) => t,
            Err(e) => {
                out.skipped.push((path, format!("cannot stat: {e}")));
                continue;
            }
        };
        if ft.is_symlink() {
            out.skipped
                .push((path, "link or junction not followed".into()));
        } else if ft.is_dir() {
            walk(&path, out);
        } else if ft.is_file() {
            match entry.metadata().and_then(|m| Ok((m.len(), mtime_ns(&m)?))) {
                Ok((size, mtime_ns)) => out.files.push(Found {
                    path,
                    size,
                    mtime_ns,
                }),
                Err(e) => out.skipped.push((path, format!("cannot stat: {e}"))),
            }
        }
    }
}

/// Stats one path for import. Links and junctions are refused, like in folder discovery.
pub fn stat_file(path: &Path) -> io::Result<Found> {
    let path = std::path::absolute(path)?;
    let m = fs::symlink_metadata(&path)?;
    if m.file_type().is_symlink() {
        return Err(io::Error::other("link or junction not followed"));
    }
    if !m.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    Ok(Found {
        size: m.len(),
        mtime_ns: mtime_ns(&m)?,
        path,
    })
}

/// `1970-01-01T00:00:00Z` style text from Unix seconds (no external date library).
pub fn rfc3339_from_unix(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_formatted_correctly() {
        assert_eq!(rfc3339_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_unix(1_609_459_200), "2021-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_unix(1_709_164_799), "2024-02-28T23:59:59Z");
        assert_eq!(rfc3339_from_unix(1_709_164_800), "2024-02-29T00:00:00Z"); // leap day
        assert_eq!(rfc3339_from_unix(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(rfc3339_from_unix(-1), "1969-12-31T23:59:59Z");
        assert_eq!(rfc3339_from_unix(4_102_444_799), "2099-12-31T23:59:59Z");
    }
}
