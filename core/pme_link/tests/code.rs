use pme_identity::Fingerprint;
use pme_link::{CodeError, PairingCode};

fn sample() -> PairingCode {
    PairingCode {
        token_id: [1, 2, 3, 4, 5, 6, 7, 8],
        secret: core::array::from_fn(|i| 0xa0 + i as u8),
        hub: Fingerprint::from_bytes(core::array::from_fn(|i| (i * 7) as u8)),
    }
}

#[test]
fn round_trip_and_shape() {
    let c = sample();
    let s = c.encode();
    assert_eq!(s.len(), 96 + 23, "24 groups of 4 with 23 separators");
    assert!(s.split('-').all(|g| g.len() == 4));
    assert_eq!(PairingCode::decode(&s).unwrap(), c);
    assert_eq!(c.token_id_hex(), "0102030405060708");
    assert_eq!(c.secret_hex().len(), 32);
}

#[test]
fn every_single_character_change_is_detected() {
    let s: Vec<char> = sample().encode().chars().collect();
    let mut caught = 0;
    for i in (0..s.len()).filter(|i| s[*i] != '-') {
        let mut t = s.clone();
        t[i] = if t[i] == 'q' { 'r' } else { 'q' };
        let t: String = t.into_iter().collect();
        match PairingCode::decode(&t) {
            Err(CodeError::Mistyped) | Err(CodeError::Malformed) => caught += 1,
            other => panic!("change at {i} not detected: {other:?}"),
        }
    }
    assert_eq!(caught, 96);
}

#[test]
fn malformed_codes_are_refused() {
    let s = sample().encode();
    assert_eq!(
        PairingCode::decode(&s[..s.len() - 5]),
        Err(CodeError::Malformed)
    );
    assert_eq!(
        PairingCode::decode(&s.replacen('a', "1", 1)),
        Err(CodeError::Malformed),
        "1 is outside the alphabet"
    );
    assert_eq!(PairingCode::decode(""), Err(CodeError::Malformed));
}

#[test]
fn the_secret_is_not_printed() {
    let c = sample();
    let shown = format!("{c:?}");
    assert!(!shown.contains(&c.secret_hex()));
}
