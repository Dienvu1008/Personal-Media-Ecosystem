//! Key file storage (proposal D8, Reviewer decision Q3).
//!
//! File layout: the 7 bytes `PMEKI1\n`, one byte naming the protection (`D` DPAPI, `F` plain file),
//! then the payload: the DPAPI blob, or the PKCS#8 key itself. A key file is created once and never
//! overwritten.

use crate::{Error, Identity, Result};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 7] = b"PMEKI1\n";

/// How the private key is protected at rest. Recorded in the Device registry so the Hub can show
/// a Device whose key is not in a platform store (device-identity 4.1 step 3, A-N07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyProtection {
    /// Windows DPAPI, bound to the current user.
    PlatformStore,
    /// A file readable only by its owner (mode 0600). Weaker than a platform store.
    OwnerOnlyFile,
}

impl KeyProtection {
    pub fn as_str(self) -> &'static str {
        match self {
            KeyProtection::PlatformStore => "platform-store",
            KeyProtection::OwnerOnlyFile => "owner-only-file",
        }
    }
    pub fn parse(s: &str) -> Option<KeyProtection> {
        match s {
            "platform-store" => Some(KeyProtection::PlatformStore),
            "owner-only-file" => Some(KeyProtection::OwnerOnlyFile),
            _ => None,
        }
    }
    fn tag(self) -> u8 {
        match self {
            KeyProtection::PlatformStore => b'D',
            KeyProtection::OwnerOnlyFile => b'F',
        }
    }
}

/// The protection this platform uses for new key files.
pub fn platform_protection() -> KeyProtection {
    if cfg!(windows) {
        KeyProtection::PlatformStore
    } else {
        KeyProtection::OwnerOnlyFile
    }
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".tmp");
    PathBuf::from(s)
}

#[cfg(unix)]
fn create_owner_only(path: &Path) -> std::io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn create_owner_only(path: &Path) -> std::io::Result<fs::File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

#[cfg(unix)]
fn publish(tmp: &Path, path: &Path) -> std::io::Result<()> {
    // A hard link fails when the target exists, so an existing key is never replaced.
    fs::hard_link(tmp, path)?;
    fs::remove_file(tmp)
}

#[cfg(not(unix))]
fn publish(tmp: &Path, path: &Path) -> std::io::Result<()> {
    // On Windows a rename fails when the target exists.
    fs::rename(tmp, path)
}

/// Writes `secret` to a new protected file. With `replace`, an existing file is replaced;
/// otherwise an existing file is an `AlreadyExists` error and is left unchanged.
fn write_protected(
    path: &Path,
    magic: &[u8; 7],
    secret: &[u8],
    replace: bool,
) -> Result<KeyProtection> {
    if path.exists() && !replace {
        return Err(Error::AlreadyExists);
    }
    let protection = platform_protection();
    let payload = match protection {
        KeyProtection::PlatformStore => protect(secret)?,
        KeyProtection::OwnerOnlyFile => secret.to_vec(),
    };
    let tmp = tmp_path(path);
    // A leftover from an interrupted write holds no published key; it is replaced.
    let _ = fs::remove_file(&tmp);
    let result = (|| -> std::io::Result<()> {
        let mut f = create_owner_only(&tmp)?;
        f.write_all(magic)?;
        f.write_all(&[protection.tag()])?;
        f.write_all(&payload)?;
        f.sync_all()?;
        drop(f);
        if replace && path.exists() {
            fs::remove_file(path)?;
        }
        publish(&tmp, path)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            return Err(Error::AlreadyExists);
        }
        return Err(Error::Io(e));
    }
    if let Some(dir) = path.parent() {
        sync_dir(dir);
    }
    Ok(protection)
}

fn read_protected(path: &Path, magic: &[u8; 7]) -> Result<Option<(Vec<u8>, KeyProtection)>> {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Error::Io(e)),
    };
    check_mode(path)?;
    if bytes.len() < magic.len() + 1 || &bytes[..magic.len()] != magic {
        return Err(Error::BadKeyFile);
    }
    let payload = &bytes[magic.len() + 1..];
    Ok(Some(match bytes[magic.len()] {
        b'D' => (unprotect(payload)?, KeyProtection::PlatformStore),
        b'F' => (payload.to_vec(), KeyProtection::OwnerOnlyFile),
        _ => return Err(Error::BadKeyFile),
    }))
}

/// Writes a new key file for `identity`. Fails with `AlreadyExists` when one is there.
pub fn save_new(path: &Path, identity: &Identity) -> Result<KeyProtection> {
    write_protected(path, MAGIC, identity.private_key_pkcs8(), false)
}

const SECRET_MAGIC: &[u8; 7] = b"PMESK1\n";

/// Stores another secret (the Hub's seal key, a target credential) with the same protection as
/// the identity key: DPAPI on Windows, a 0600 file elsewhere. `replace` allows overwriting.
pub fn save_secret(path: &Path, secret: &[u8], replace: bool) -> Result<KeyProtection> {
    write_protected(path, SECRET_MAGIC, secret, replace)
}

/// Loads a secret written by `save_secret`, or `None` when there is no file.
pub fn load_secret(path: &Path) -> Result<Option<(Vec<u8>, KeyProtection)>> {
    read_protected(path, SECRET_MAGIC)
}
#[cfg(unix)]
fn sync_dir(dir: &Path) {
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_dir(_dir: &Path) {}

#[cfg(unix)]
fn check_mode(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(path)?.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(Error::KeyFileTooOpen { mode });
    }
    Ok(())
}

#[cfg(not(unix))]
fn check_mode(_path: &Path) -> Result<()> {
    Ok(())
}

/// Loads the identity stored at `path`, or `None` when there is no key file.
pub fn load(path: &Path) -> Result<Option<(Identity, KeyProtection)>> {
    match read_protected(path, MAGIC)? {
        None => Ok(None),
        Some((pkcs8, p)) => Ok(Some((Identity::from_pkcs8(&pkcs8)?, p))),
    }
}

/// Loads the identity at `path`, creating a new one when there is none. `true` means created.
pub fn load_or_create(path: &Path) -> Result<(Identity, KeyProtection, bool)> {
    if let Some((id, p)) = load(path)? {
        return Ok((id, p, false));
    }
    let id = Identity::generate()?;
    let p = save_new(path, &id)?;
    Ok((id, p, true))
}

#[cfg(windows)]
use dpapi::{protect, unprotect};

#[cfg(not(windows))]
fn protect(_: &[u8]) -> Result<Vec<u8>> {
    Err(Error::PlatformStore(
        "no platform store on this system".into(),
    ))
}

#[cfg(not(windows))]
fn unprotect(_: &[u8]) -> Result<Vec<u8>> {
    Err(Error::PlatformStore(
        "this key file was protected by DPAPI on Windows".into(),
    ))
}

#[cfg(windows)]
mod dpapi {
    //! Windows DPAPI for the current user. The only unsafe code outside pme_sandbox: two calls into
    //! crypt32 and the release of the buffer they return.
    #![allow(unsafe_code)]

    use crate::{Error, Result};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };

    /// Extra input mixed into the protection, so another program that unprotects blobs for the
    /// same user does not open this one by accident. It is not a secret.
    const ENTROPY: &[u8] = b"pme-identity-key-v1";

    fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        }
    }

    fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        // SAFETY: on success the API returns a buffer of `cbData` bytes allocated with LocalAlloc;
        // it is copied once and then released with LocalFree exactly once.
        unsafe {
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData as _);
            v
        }
    }

    pub(super) fn protect(data: &[u8]) -> Result<Vec<u8>> {
        let input = blob(data);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: input and entropy point to live slices for the duration of the call; the API
        // does not write through them. `out` is a valid out-parameter.
        let ok = unsafe {
            CryptProtectData(
                &input,
                std::ptr::null(),
                &entropy,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(Error::PlatformStore(format!(
                "CryptProtectData failed: {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(take(out))
    }

    pub(super) fn unprotect(data: &[u8]) -> Result<Vec<u8>> {
        let input = blob(data);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: as in `protect`. The description out-parameter is not requested (null).
        let ok = unsafe {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                &entropy,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(Error::PlatformStore(format!(
                "CryptUnprotectData failed: {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(take(out))
    }
}
