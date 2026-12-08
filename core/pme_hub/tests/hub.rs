//! Hub and Device over real TLS on the loopback interface (increment 02.1).
//!
//! 02-A1: an unpaired Device asking for the manifest, a media object and an ingest is refused three
//! times, with three audit entries. 02-A6: a Device revoked while offline is refused on reconnect
//! with the reason code "revoked", and its earlier sessions are invalid.

use pme_catalog::{AuditRecord, DeviceState, RevocationReason};
use pme_hub::{Hub, HubOptions, ManualClock, Running};
use pme_identity::Identity;
use pme_link::protocol::{PROTOCOL_VERSION, PairRequest, reason};
use pme_link::{DeviceDir, HubClient, HubPin, LinkError, PairProgress, PairingCode};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

const T0: i64 = 1_800_000_000;
static N: AtomicU32 = AtomicU32::new(0);

struct Env {
    dir: PathBuf,
    clock: Arc<ManualClock>,
    hub: Option<Hub>,
    running: Option<Running>,
}

impl Env {
    fn new() -> Env {
        let dir = std::env::temp_dir().join(format!(
            "pme-hub-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut env = Env {
            dir,
            clock: Arc::new(ManualClock::new(T0)),
            hub: None,
            running: None,
        };
        env.start("127.0.0.1:0");
        env
    }

    fn start(&mut self, listen: &str) {
        let hub = Hub::open(
            &self.dir.join("hub"),
            self.clock.clone(),
            HubOptions::default(),
        )
        .unwrap();
        self.running = Some(Running::start(hub.clone(), listen.parse().unwrap()).unwrap());
        self.hub = Some(hub);
    }

    /// Stops the Hub process state completely (all in-memory sessions are lost) and starts again.
    fn restart(&mut self) {
        let addr = self.addr();
        self.running = None;
        self.hub = None;
        self.start(&addr);
    }

    fn hub(&self) -> &Hub {
        self.hub.as_ref().unwrap()
    }

    fn addr(&self) -> String {
        self.running.as_ref().unwrap().address.to_string()
    }

    fn device(&self, name: &str) -> DeviceDir {
        DeviceDir::new(&self.dir.join(name))
    }

    fn pair(&self, dev: &DeviceDir) -> HubPin {
        let code = self.hub().start_pairing("local-admin:test").unwrap();
        let pending = dev
            .begin_pairing(&self.addr(), &code.code, "Laptop")
            .unwrap();
        self.hub()
            .confirm(&pending.device_id, "local-admin:test")
            .unwrap();
        match dev.poll_pairing().unwrap() {
            PairProgress::Paired(pin, _) => pin,
            other => panic!("not paired: {other:?}"),
        }
    }

    fn audit(&self) -> Vec<AuditRecord> {
        self.hub().read(|c| c.list_audit(0, 10_000).unwrap())
    }

    fn refusals_since(&self, seq: u64) -> Vec<AuditRecord> {
        self.audit()
            .into_iter()
            .filter(|a| a.seq > seq && a.kind == "access.refused")
            .collect()
    }

    fn last_seq(&self) -> u64 {
        self.audit().last().map(|a| a.seq).unwrap_or(0)
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        self.running = None;
        self.hub = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn stub_offer() -> pme_link::protocol::IngestOffer {
    pme_link::protocol::IngestOffer {
        protocol: PROTOCOL_VERSION,
        op_id: "0".repeat(32),
        hub_asset_id: None,
        content_hash: HASH.into(),
        size: 1,
        chunk_size: 1,
        chunk_hashes: vec![HASH.into()],
        original_name: "a.jpg".into(),
        source_mtime_ns: 0,
        privacy: "Normal".into(),
    }
}

const HASH: &str = "00000000000000000000000000000000000000000000000000000000000000aa";

#[test]
fn pairing_ceremony_end_to_end() {
    let env = Env::new();
    let dev = env.device("laptop");
    let code = env.hub().start_pairing("local-admin:test").unwrap();
    assert_eq!(code.expires_at, T0 + 15 * 60);
    let pending = dev
        .begin_pairing(&env.addr(), &code.code, "Laptop")
        .unwrap();
    assert_eq!(pending.hub, env.hub().fingerprint());

    // Steps 6 to 8: the Hub shows the same Device fingerprint the Device shows.
    let at_hub = env.hub().pending().unwrap();
    assert_eq!(at_hub.len(), 1);
    assert_eq!(at_hub[0].fingerprint, pending.device.to_hex());
    assert_eq!(at_hub[0].display_name, "Laptop");

    assert!(matches!(
        dev.poll_pairing().unwrap(),
        PairProgress::Waiting(_)
    ));
    // Not confirmed yet: no session, no scope.
    assert!(matches!(dev.connect(), Err(LinkError::NotPaired)));

    env.hub()
        .confirm(&pending.device_id, "local-admin:test")
        .unwrap();
    let PairProgress::Paired(pin, grant) = dev.poll_pairing().unwrap() else {
        panic!()
    };
    assert_eq!(pin.device_id, pending.device_id);
    assert_eq!(grant.expires_at, T0 + 15 * 60);
    assert_eq!(grant.credential_expires_at, T0 + 30 * 24 * 3600);
    assert!(dev.pending().unwrap().is_none());

    let mut s = dev.connect().unwrap();
    assert_eq!(s.call(|c, t| c.manifest(t, 0)).unwrap().entries.len(), 0);
    assert_eq!(s.object(HASH).unwrap().status, "not_implemented");

    let kinds: Vec<String> = env.audit().into_iter().map(|a| a.kind).collect();
    for k in [
        "pairing.token_issued",
        "pairing.presented",
        "device.enrolled",
        "device.credential_renewed",
    ] {
        assert!(kinds.contains(&k.to_string()), "missing {k}: {kinds:?}");
    }
    assert!(
        env.hub()
            .read(|c| c.verify_audit_chain().unwrap().1.is_empty())
    );
}

#[test]
fn a_device_refuses_a_hub_with_another_key_and_the_token_stays_unused() {
    let env_a = Env::new();
    let env_b = Env::new();
    let code = env_a.hub().start_pairing("local-admin:test").unwrap();
    let dev = env_a.device("phone");
    // The code pins Hub A; Hub B answers at the address.
    let err = dev
        .begin_pairing(&env_b.addr(), &code.code, "Phone")
        .unwrap_err();
    assert!(matches!(err, LinkError::NotTheHub), "{err}");
    assert_eq!(
        env_a.hub().read(|c| c.open_pairing_tokens(T0).unwrap()),
        1,
        "token unused"
    );
    assert!(dev.own_fingerprint().unwrap().is_none(), "no key kept");
    // The real Hub still accepts it.
    dev.begin_pairing(&env_a.addr(), &code.code, "Phone")
        .unwrap();
}

#[test]
fn a_mistyped_code_is_caught_before_any_connection() {
    let env = Env::new();
    let code = env.hub().start_pairing("local-admin:test").unwrap().code;
    let mut chars: Vec<char> = code.chars().collect();
    chars[10] = if chars[10] == 'a' { 'b' } else { 'a' };
    let typo: String = chars.into_iter().collect();
    let err = env
        .device("x")
        .begin_pairing(&env.addr(), &typo, "X")
        .unwrap_err();
    assert!(matches!(err, LinkError::Code(_)), "{err}");
    // Separators and case do not matter.
    let relaxed = code.replace('-', " ").to_uppercase();
    assert!(PairingCode::decode(&relaxed).is_ok());
}

/// 02-A1, no pairing open: the connection of an unknown key is closed right after the handshake.
#[test]
fn a01_unpaired_device_is_refused_three_times_with_three_audit_entries() {
    let env = Env::new();
    let stranger = Identity::generate().unwrap();
    let before = env.last_seq();
    let mut c = HubClient::new(&env.addr(), &stranger, env.hub().fingerprint()).unwrap();
    assert!(c.manifest("00", 0).is_err());
    c.disconnect();
    assert!(c.object("00", HASH).is_err());
    c.disconnect();
    assert!(c.offer("00", &stub_offer()).is_err());
    let refused = env.refusals_since(before);
    assert_eq!(refused.len(), 3, "{refused:?}");
    for r in &refused {
        assert_eq!(r.subject, stranger.fingerprint().to_hex());
        assert!(
            r.detail.contains("\"reason\":\"unknown-device\""),
            "{}",
            r.detail
        );
        // Refused right after the handshake, before any request was read.
        assert!(r.detail.contains("\"request\":\"connect\""), "{}", r.detail);
    }
    assert!(env.hub().devices().unwrap().is_empty());
}

/// 02-A1 while a pairing token is open: the unknown key gets a channel, but only pairing is served.
#[test]
fn a01_unpaired_device_during_a_pairing_window_is_refused_per_request() {
    let env = Env::new();
    env.hub().start_pairing("local-admin:test").unwrap();
    let stranger = Identity::generate().unwrap();
    let before = env.last_seq();
    let mut c = HubClient::new(&env.addr(), &stranger, env.hub().fingerprint()).unwrap();
    let results = vec![
        c.manifest("00", 0).map(|_| ()),
        c.object("00", HASH).map(|_| ()),
        c.offer("00", &stub_offer()).map(|_| ()),
    ];
    for r in results {
        match r {
            Err(LinkError::Refused {
                status: 403,
                reason: why,
            }) => {
                assert_eq!(why, reason::REFUSED)
            }
            other => panic!("not refused: {other:?}"),
        }
    }
    let refused = env.refusals_since(before);
    assert_eq!(refused.len(), 3);
    let requests: Vec<_> = refused.iter().map(|r| r.detail.clone()).collect();
    assert!(requests[0].contains("GET /v1/manifest"));
    assert!(requests[1].contains(&format!("GET /v1/objects/{HASH}")));
    assert!(requests[2].contains("POST /v1/ingest"));
    assert!(refused.iter().all(|r| r.detail.contains("unknown-device")));
    // It cannot start a session either.
    assert!(matches!(
        c.start_session(),
        Err(LinkError::Refused { status: 403, .. })
    ));
}

#[test]
fn a_paired_device_needs_its_own_unexpired_token_on_every_request() {
    let env = Env::new();
    let a = env.device("a");
    let b = env.device("b");
    env.pair(&a);
    env.pair(&b);
    let mut sa = a.connect().unwrap();
    let token_a = sa.grant().access_token.clone();

    // No token.
    let key_b = pme_identity::load(&env.dir.join("b").join("identity.key"))
        .unwrap()
        .unwrap()
        .0;
    let mut cb = HubClient::new(&env.addr(), &key_b, env.hub().fingerprint()).unwrap();
    let r = cb
        .request(hyper::Method::GET, "/v1/manifest", None, None)
        .unwrap();
    assert_eq!(r.status, 401);
    // A's token on B's connection: bound to another key.
    let before = env.last_seq();
    assert!(matches!(
        cb.manifest(&token_a, 0),
        Err(LinkError::Refused { status: 401, .. })
    ));
    assert!(
        env.refusals_since(before)[0]
            .detail
            .contains("access-token-bound-to-another-key")
    );
    // A random token.
    assert!(cb.manifest(&"ab".repeat(32), 0).is_err());

    // Tokens expire after 15 minutes; a new session gives a new one.
    assert!(sa.call(|c, t| c.manifest(t, 0)).is_ok());
    env.clock.advance(15 * 60);
    match sa.call(|c, t| c.manifest(t, 0)) {
        Err(LinkError::Refused {
            status: 401,
            reason: why,
        }) => {
            assert_eq!(why, reason::TOKEN_EXPIRED)
        }
        other => panic!("{other:?}"),
    }
    let mut sa = a.connect().unwrap();
    assert!(sa.call(|c, t| c.manifest(t, 0)).is_ok());
}

/// 02-A6.
#[test]
fn a06_device_revoked_while_offline_is_refused_on_reconnect_and_old_sessions_are_invalid() {
    let mut env = Env::new();
    let dev = env.device("phone");
    let pin = env.pair(&dev);
    let key = pme_identity::load(&env.dir.join("phone").join("identity.key"))
        .unwrap()
        .unwrap()
        .0;
    let old_token = {
        let mut s = dev.connect().unwrap();
        assert!(s.call(|c, t| c.manifest(t, 0)).is_ok());
        s.grant().access_token.clone()
    };
    // The Device goes offline (its connection is gone) and is revoked at the Hub.
    let version = env
        .hub()
        .revoke(&pin.device_id, RevocationReason::Lost, "local-admin:test")
        .unwrap();
    assert_eq!(version, 1);
    assert_eq!(env.hub().live_sessions(), 0);

    // Its earlier session is invalid: the old token on a new connection with its own key.
    let before = env.last_seq();
    let mut c = HubClient::new(&env.addr(), &key, env.hub().fingerprint()).unwrap();
    assert!(matches!(c.manifest(&old_token, 0), Err(LinkError::Revoked)));
    assert!(matches!(c.start_session(), Err(LinkError::Revoked)));
    let refused = env.refusals_since(before);
    assert_eq!(refused.len(), 2);
    assert!(
        refused
            .iter()
            .all(|r| r.detail.contains("\"reason\":\"revoked\""))
    );

    // A Hub restart does not bring it back.
    drop(c);
    env.restart();
    let mut c = HubClient::new(&env.addr(), &key, env.hub().fingerprint()).unwrap();
    assert!(matches!(c.manifest(&old_token, 0), Err(LinkError::Revoked)));

    // The Device in the user's hands learns "revoked" and removes its credentials.
    assert!(matches!(dev.connect(), Err(LinkError::Revoked)));
    assert!(dev.paired().unwrap().is_none());
    assert!(dev.own_fingerprint().unwrap().is_none());
    let rec = env
        .hub()
        .read(|c| c.device(&pin.device_id).unwrap().unwrap());
    assert_eq!(rec.state, DeviceState::Revoked);

    // Pairing again makes a new identity; the old one stays revoked.
    let pin2 = env.pair(&dev);
    assert_ne!(pin2.device_id, pin.device_id);
    assert_eq!(
        env.hub()
            .read(|c| c.device(&pin.device_id).unwrap().unwrap().state),
        DeviceState::Revoked
    );
}

#[test]
fn revocation_ends_an_open_connection() {
    let env = Env::new();
    let dev = env.device("tablet");
    let pin = env.pair(&dev);
    let key = pme_identity::load(&env.dir.join("tablet").join("identity.key"))
        .unwrap()
        .unwrap()
        .0;
    let mut c = HubClient::new(&env.addr(), &key, env.hub().fingerprint()).unwrap();
    let grant = c.start_session().unwrap();
    assert!(c.manifest(&grant.access_token, 0).is_ok());
    assert_eq!(env.hub().open_connections(), 1);
    env.hub()
        .revoke(&pin.device_id, RevocationReason::Stolen, "local-admin:test")
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while env.hub().open_connections() > 0 && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(
        env.hub().open_connections(),
        0,
        "connection closed by the Hub"
    );
    // The next request (on a new connection) is refused as revoked.
    let r = c.manifest(&grant.access_token, 0);
    let r = match r {
        Err(LinkError::Revoked) => r,
        _ => c.manifest(&grant.access_token, 0),
    };
    assert!(matches!(r, Err(LinkError::Revoked)), "{r:?}");
}

#[test]
fn a_pairing_not_confirmed_in_time_is_rejected_and_the_device_cleans_up() {
    let env = Env::new();
    let dev = env.device("late");
    let code = env.hub().start_pairing("local-admin:test").unwrap();
    let pending = dev.begin_pairing(&env.addr(), &code.code, "Late").unwrap();
    env.clock.advance(15 * 60);
    assert!(matches!(
        dev.poll_pairing().unwrap(),
        PairProgress::Rejected
    ));
    assert!(dev.own_fingerprint().unwrap().is_none());
    let rec = env
        .hub()
        .read(|c| c.device(&pending.device_id).unwrap().unwrap());
    assert_eq!(rec.state, DeviceState::Rejected);
}

#[test]
fn wrong_secrets_void_the_token_and_attempts_are_rate_limited() {
    let env = Env::new();
    let issued = env.hub().start_pairing("local-admin:test").unwrap();
    let code = PairingCode::decode(&issued.code).unwrap();
    let key = Identity::generate().unwrap();
    let mut c = HubClient::new(&env.addr(), &key, code.hub).unwrap();
    let mut req = PairRequest {
        protocol: PROTOCOL_VERSION,
        token_id: code.token_id_hex(),
        secret: "00".repeat(16),
        name: "Guess".into(),
        key_protection: "owner-only-file".into(),
        device_class: "desktop".into(),
    };
    for _ in 0..5 {
        match c.pair(&req) {
            Err(LinkError::Refused {
                status: 403,
                reason: why,
            }) => {
                assert_eq!(why, reason::TOKEN_REFUSED)
            }
            other => panic!("{other:?}"),
        }
    }
    req.secret = code.secret_hex();
    assert!(c.pair(&req).is_err(), "voided after 5 wrong secrets");
    for _ in 0..4 {
        let _ = c.pair(&req);
    }
    match c.pair(&req) {
        Err(LinkError::Refused { status: 429, .. }) => {}
        other => panic!("11th attempt in a minute: {other:?}"),
    }
}

#[test]
fn another_protocol_version_is_refused() {
    let env = Env::new();
    env.hub().start_pairing("local-admin:test").unwrap();
    let key = Identity::generate().unwrap();
    let mut c = HubClient::new(&env.addr(), &key, env.hub().fingerprint()).unwrap();
    let r = c
        .request(
            hyper::Method::POST,
            "/v1/session",
            None,
            Some("{\"protocol\":2}".into()),
        )
        .unwrap();
    assert_eq!(r.status, 400);
    assert!(String::from_utf8_lossy(&r.body).contains(reason::PROTOCOL));
}

#[test]
fn a_client_without_a_certificate_is_refused_at_the_handshake_and_audited() {
    let env = Env::new();
    env.hub().start_pairing("local-admin:test").unwrap();
    let before = env.last_seq();
    let config = rustls::ClientConfig::builder_with_provider(pme_link::tls::provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(pme_link::tls::PinnedHub::new(env.hub().fingerprint()))
        .with_no_client_auth();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let addr = env.addr();
    let outcome = rt.block_on(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
        let name = rustls::pki_types::ServerName::try_from("pme-hub").unwrap();
        let connector = tokio_rustls::TlsConnector::from(Arc::new(config));
        let Ok(mut tls) = connector.connect(name, tcp).await else {
            return 0;
        };
        // TLS 1.3: the server's refusal arrives after the client finished its side.
        let _ = tls
            .write_all(b"GET /v1/manifest HTTP/1.1\r\nhost: pme-hub\r\n\r\n")
            .await;
        let mut buf = [0u8; 64];
        tls.read(&mut buf).await.unwrap_or(0)
    });
    assert_eq!(outcome, 0, "no HTTP answer without a client certificate");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let refused = loop {
        let r = env.refusals_since(before);
        if !r.is_empty() || std::time::Instant::now() > deadline {
            break r;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].subject, "none");
    assert!(refused[0].detail.contains("\"request\":\"handshake\""));
    // TLS itself refused it (mandatory client authentication), not the check after the handshake.
    assert!(
        !refused[0].detail.contains("no-client-certificate"),
        "{}",
        refused[0].detail
    );
}

#[cfg(unix)]
#[test]
fn the_hub_refuses_a_data_folder_other_users_can_open() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("pme-hub-open-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let clock = Arc::new(ManualClock::new(T0));
    match Hub::open(&dir, clock.clone(), HubOptions::default()) {
        Err(pme_hub::HubError::FolderTooOpen { mode: 0o755 }) => {}
        Err(e) => panic!("{e}"),
        Ok(_) => panic!("a 0755 folder was accepted"),
    }
    assert!(!dir.join("identity.key").exists(), "nothing written");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(Hub::open(&dir, clock, HubOptions::default()).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn administration_requests_drive_the_same_operations() {
    use pme_hub::AdminRequest;
    let env = Env::new();
    let r = env
        .hub()
        .admin(&AdminRequest::PairStart, "local-admin:uid=1000");
    assert!(r.ok);
    let code = r.result["code"].as_str().unwrap().to_string();
    let dev = env.device("cli");
    let pending = dev.begin_pairing(&env.addr(), &code, "Cli").unwrap();
    let list = env
        .hub()
        .admin(&AdminRequest::PairList, "local-admin:uid=1000");
    assert_eq!(list.result[0]["fingerprint"], pending.device.to_hex());
    assert_eq!(
        list.result[0]["fingerprint_grouped"],
        pending.device.grouped()
    );
    let ok = env.hub().admin(
        &AdminRequest::PairConfirm {
            device_id: pending.device_id.clone(),
        },
        "local-admin:uid=1000",
    );
    assert!(ok.ok, "{:?}", ok.error);
    let bad = env.hub().admin(
        &AdminRequest::Revoke {
            device_id: pending.device_id.clone(),
            reason: "bored".into(),
        },
        "local-admin:uid=1000",
    );
    assert!(!bad.ok);
    let rev = env.hub().admin(
        &AdminRequest::Revoke {
            device_id: pending.device_id.clone(),
            reason: "retired".into(),
        },
        "local-admin:uid=1000",
    );
    assert_eq!(rev.result["revocation_list_version"], 1);
    let enrolled = env
        .audit()
        .into_iter()
        .find(|a| a.kind == "device.enrolled")
        .unwrap();
    assert!(enrolled.detail.contains("local-admin:uid=1000"));
}
