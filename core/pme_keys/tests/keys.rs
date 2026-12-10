use pme_keys::object::{self, CHUNK, HEADER_LEN};
use pme_keys::{Key, KeyError, RecoverySecret, SealKey, label, seal_to};

#[test]
fn recovery_code_round_trip_checksum_and_verifier() {
    let kr = RecoverySecret::generate();
    let code = kr.code();
    assert_eq!(code.replace('-', "").len(), 58);
    let back = RecoverySecret::from_code(&code.to_uppercase().replace('-', " ")).unwrap();
    assert_eq!(back.kek().id(), kr.kek().id());
    assert_eq!(back.verifier(), kr.verifier());
    // Every single-character change is caught by the checksum or the alphabet.
    let chars: Vec<char> = code.chars().collect();
    for i in (0..chars.len()).filter(|i| chars[*i] != '-') {
        let mut t = chars.clone();
        t[i] = if t[i] == 'q' { 'r' } else { 'q' };
        let t: String = t.into_iter().collect();
        assert!(RecoverySecret::from_code(&t).is_err(), "change at {i}");
    }
    assert!(matches!(
        RecoverySecret::check(&RecoverySecret::generate().code(), &kr.verifier()),
        Err(KeyError::CodeWrong)
    ));
    assert!(RecoverySecret::check(&code, &kr.verifier()).is_ok());
    // The verifier, the KEK and its id are different values and none is the code's secret.
    assert_ne!(kr.verifier(), pme_keys::hex(kr.kek().expose()));
    assert!(!format!("{kr:?}").contains(&code));
}

#[test]
fn wrapping_is_bound_to_the_key_and_the_label() {
    let kek = Key::generate();
    let kb = Key::generate();
    let w = kek.wrap(label::KB_UNDER_RECOVERY, &kb);
    assert_eq!(
        kek.unwrap(label::KB_UNDER_RECOVERY, &w).unwrap().id(),
        kb.id()
    );
    assert!(kek.unwrap(label::DEK, &w).is_err(), "another label");
    assert!(
        Key::generate()
            .unwrap(label::KB_UNDER_RECOVERY, &w)
            .is_err(),
        "another key"
    );
    let mut bad = w.clone();
    bad[30] ^= 1;
    assert!(kek.unwrap(label::KB_UNDER_RECOVERY, &bad).is_err());
    assert!(
        !w.windows(32).any(|x| x == kb.expose()),
        "no key bytes in the wrapped form"
    );
    assert!(!format!("{kb:?}").contains(&pme_keys::hex(kb.expose())));
}

#[test]
fn sealing_to_the_hub_key() {
    let hub = SealKey::generate();
    let kb = Key::generate();
    let sealed = seal_to(&hub.public(), kb.expose()).unwrap();
    assert_eq!(hub.open_sealed(&sealed).unwrap(), kb.expose());
    assert!(SealKey::generate().open_sealed(&sealed).is_err());
    let mut bad = sealed.clone();
    bad[40] ^= 1;
    assert!(hub.open_sealed(&bad).is_err());
    assert!(
        seal_to(&[0u8; 32], b"x").is_err(),
        "a low-order point is refused"
    );
}

fn enc(k: &Key, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    object::encrypt(k, &mut &data[..], &mut out).unwrap();
    out
}

fn dec(k: &Key, data: &[u8]) -> Result<Vec<u8>, object::ObjectError> {
    let mut out = Vec::new();
    object::decrypt(k, &mut &data[..], &mut out).map(|_| out)
}

#[test]
fn objects_round_trip_at_every_chunk_edge() {
    let k = Key::generate();
    for len in [0, 1, CHUNK - 1, CHUNK, CHUNK + 1, 2 * CHUNK, 2 * CHUNK + 7] {
        let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        let c = enc(&k, &data);
        assert_eq!(c.len() as u64, object::encrypted_len(len as u64), "{len}");
        assert_eq!(dec(&k, &c).unwrap(), data, "{len}");
        assert_eq!(object::key_id_of(&c).unwrap(), k.id());
    }
    // Two encryptions of the same bytes differ (random prefix).
    assert_ne!(enc(&k, b"same"), enc(&k, b"same"));
}

#[test]
fn objects_refuse_truncation_extension_reordering_and_changes() {
    let k = Key::generate();
    let data: Vec<u8> = (0..3 * CHUNK + 100).map(|i| (i % 253) as u8).collect();
    let c = enc(&k, &data);
    let full = CHUNK + 16;
    let chunk = |i: usize| &c[HEADER_LEN + i * full..(HEADER_LEN + (i + 1) * full).min(c.len())];
    // Cut at a chunk boundary.
    assert!(dec(&k, &c[..HEADER_LEN + 3 * full]).is_err());
    // Cut inside a chunk, and the last chunk removed entirely.
    assert!(dec(&k, &c[..c.len() - 5]).is_err());
    // Extended.
    let mut ext = c.clone();
    ext.extend_from_slice(&[0u8; 32]);
    assert!(dec(&k, &ext).is_err());
    // Two chunks swapped.
    let mut swapped = c[..HEADER_LEN].to_vec();
    for i in [1, 0, 2, 3] {
        swapped.extend_from_slice(chunk(i));
    }
    assert!(dec(&k, &swapped).is_err());
    // A chunk repeated.
    let mut rep = c[..HEADER_LEN].to_vec();
    for i in [0, 0, 1, 2, 3] {
        rep.extend_from_slice(chunk(i));
    }
    assert!(dec(&k, &rep).is_err());
    // One bit in the body, one in the header.
    let mut b = c.clone();
    b[HEADER_LEN + full + 9] ^= 1;
    assert!(dec(&k, &b).is_err());
    let mut h = c.clone();
    h[30] ^= 1;
    assert!(dec(&k, &h).is_err());
    // Another key.
    assert!(dec(&Key::generate(), &c).is_err());
    assert_eq!(dec(&k, &c).unwrap(), data);
}

#[test]
fn derived_keys_and_ids_are_stable() {
    let k = Key::from_bytes([7u8; 32]);
    assert_eq!(k.id(), Key::from_bytes([7u8; 32]).id());
    assert_eq!(k.id().len(), 32);
    assert_ne!(k.derive(label::OBJECT_NAME).id(), k.id());
}
