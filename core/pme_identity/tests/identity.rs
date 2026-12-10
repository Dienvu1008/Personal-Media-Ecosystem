use pme_identity::{
    Error, Fingerprint, Identity, KeyProtection, load, load_or_create, platform_protection,
    save_new,
};
use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pme-identity-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn fingerprint_is_sha256_of_the_certificate_public_key() {
    let id = Identity::generate().unwrap();
    assert_eq!(
        Fingerprint::of_certificate(id.certificate_der()).unwrap(),
        id.fingerprint()
    );
    // Ed25519 SubjectPublicKeyInfo is 44 bytes: a fixed 12-byte prefix and the 32-byte key.
    let prefix = [
        0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
    ];
    let der = id.certificate_der();
    let at = der
        .windows(prefix.len())
        .position(|w| w == prefix)
        .expect("Ed25519 SPKI in the certificate");
    assert_eq!(
        Fingerprint::of_spki(&der[at..at + 44]),
        id.fingerprint(),
        "the fingerprint covers exactly the SubjectPublicKeyInfo"
    );
}

#[test]
fn two_identities_differ() {
    let a = Identity::generate().unwrap();
    let b = Identity::generate().unwrap();
    assert_ne!(a.fingerprint(), b.fingerprint());
    assert_ne!(a.private_key_pkcs8(), b.private_key_pkcs8());
}

#[test]
fn rebuilding_from_pkcs8_keeps_the_fingerprint() {
    let a = Identity::generate().unwrap();
    let b = Identity::from_pkcs8(a.private_key_pkcs8()).unwrap();
    assert_eq!(a.fingerprint(), b.fingerprint());
}

#[test]
fn a_non_ed25519_key_is_refused() {
    let p256 = rcgen_p256_pkcs8();
    assert!(matches!(Identity::from_pkcs8(&p256), Err(Error::Key(m)) if m.contains("not Ed25519")));
    assert!(Identity::from_pkcs8(b"not a key").is_err());
}

fn rcgen_p256_pkcs8() -> Vec<u8> {
    rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256)
        .unwrap()
        .serialize_der()
}

#[test]
fn hex_and_grouped_forms() {
    let f = Fingerprint::from_bytes(core::array::from_fn(|i| i as u8));
    assert_eq!(
        f.to_hex(),
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );
    assert_eq!(f.grouped(), "0001 0203 0405 0607 0809 0a0b 0c0d 0e0f");
    assert_eq!(Fingerprint::parse_hex(&f.to_hex()), Some(f));
    assert_eq!(Fingerprint::parse_hex(&f.to_hex().to_uppercase()), Some(f));
    assert_eq!(Fingerprint::parse_hex(&f.to_hex()[..63]), None);
    assert_eq!(
        Fingerprint::parse_hex(&format!("{}g", &f.to_hex()[..63])),
        None
    );
    // Equality uses all 32 bytes, not the displayed 16.
    let mut other = *f.as_bytes();
    other[31] ^= 1;
    let g = Fingerprint::from_bytes(other);
    assert_eq!(f.grouped(), g.grouped());
    assert_ne!(f, g);
}

#[test]
fn key_file_round_trip_and_never_overwritten() {
    let dir = scratch("roundtrip");
    let path = dir.join("identity.key");
    assert!(load(&path).unwrap().is_none());
    let (a, p, created) = load_or_create(&path).unwrap();
    assert!(created);
    assert_eq!(p, platform_protection());
    let (b, p2, created) = load_or_create(&path).unwrap();
    assert!(!created);
    assert_eq!(p2, p);
    assert_eq!(a.fingerprint(), b.fingerprint());

    let before = std::fs::read(&path).unwrap();
    let other = Identity::generate().unwrap();
    assert!(matches!(save_new(&path, &other), Err(Error::AlreadyExists)));
    assert_eq!(std::fs::read(&path).unwrap(), before, "key file unchanged");
    assert!(!dir.join("identity.key.tmp").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_key_file_does_not_hold_the_key_in_the_clear_on_windows() {
    let dir = scratch("clear");
    let path = dir.join("identity.key");
    let id = Identity::generate().unwrap();
    let p = save_new(&path, &id).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let key = id.private_key_pkcs8();
    let contains = bytes.windows(key.len()).any(|w| w == key);
    let expected = if cfg!(windows) {
        KeyProtection::PlatformStore
    } else {
        KeyProtection::OwnerOnlyFile
    };
    assert_eq!(p, expected);
    match p {
        KeyProtection::PlatformStore => {
            assert!(!contains, "DPAPI blob must not contain the PKCS#8 key");
            // The 32-byte private scalar must not appear either.
            let scalar = &key[key.len() - 32..];
            assert!(!bytes.windows(32).any(|w| w == scalar));
        }
        KeyProtection::OwnerOnlyFile => {
            assert!(
                contains,
                "plain file holds the PKCS#8 key (disclosed limitation)"
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_corrupted_key_file_is_refused() {
    let dir = scratch("corrupt");
    let path = dir.join("identity.key");
    let id = Identity::generate().unwrap();
    save_new(&path, &id).unwrap();
    let mut bytes = std::fs::read(&path).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0x55;
    write_like_owner_only(&path, &bytes);
    assert!(load(&path).is_err());
    write_like_owner_only(&path, b"something else");
    assert!(matches!(load(&path), Err(Error::BadKeyFile)));
    std::fs::remove_dir_all(&dir).unwrap();
}

fn write_like_owner_only(path: &std::path::Path, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap();
}

#[cfg(unix)]
#[test]
fn unix_key_file_is_owner_only_and_an_open_one_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("mode");
    let path = dir.join("identity.key");
    let id = Identity::generate().unwrap();
    save_new(&path, &id).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    assert!(matches!(
        load(&path),
        Err(Error::KeyFileTooOpen { mode: 0o640 })
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn secret_files_round_trip_replace_and_stay_apart_from_identity_files() {
    let dir = scratch("secret");
    let path = dir.join("hub-secret.key");
    assert!(pme_identity::load_secret(&path).unwrap().is_none());
    pme_identity::save_secret(&path, b"first secret", false).unwrap();
    assert!(matches!(
        pme_identity::save_secret(&path, b"other", false),
        Err(Error::AlreadyExists)
    ));
    assert_eq!(
        pme_identity::load_secret(&path).unwrap().unwrap().0,
        b"first secret"
    );
    pme_identity::save_secret(&path, b"second", true).unwrap();
    assert_eq!(
        pme_identity::load_secret(&path).unwrap().unwrap().0,
        b"second"
    );
    let bytes = std::fs::read(&path).unwrap();
    if cfg!(windows) {
        assert!(
            !bytes.windows(6).any(|w| w == b"second"),
            "protected by DPAPI"
        );
    }
    // A secret file is not an identity file, and the other way round.
    assert!(load(&path).is_err());
    let id_path = dir.join("identity.key");
    save_new(&id_path, &Identity::generate().unwrap()).unwrap();
    assert!(pme_identity::load_secret(&id_path).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
