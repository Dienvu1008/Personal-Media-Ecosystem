//! The Hub's decisions: who may connect, what each request may do, pairing, sessions and
//! revocation (device-identity.md sections 4 to 6). The registry in the Catalog is read on every
//! connection and every request; access tokens live only in memory (proposal N6).

use crate::clock::Clock;
use pme_catalog::{
    CatalogWriter, ConfirmResult, DeviceRecord, DeviceState, NewPairingToken, PresentResult,
    Presentation, RevocationReason,
};
use pme_identity::{Fingerprint, Identity};
use pme_import::{ImportOptions, Importer};
use pme_link::PairingCode;
use pme_link::protocol::{
    NotYet, PROTOCOL_VERSION, PairRequest, PairResponse, PairState, PairStatus, Refusal,
    SessionGrant, reason,
};
use serde::de::DeserializeOwned;
use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub(crate) use crate::ingest::parse_chunk_path;

/// Staging folder for ingest operations, inside the Hub folder.
pub const STAGING: &str = "ingest-staging";

/// The Hub's seal key (X25519), stored like the identity key.
pub const SEAL_KEY: &str = "hub-seal.key";

/// `pme_worker` next to the running program, where the Hub's install puts it.
pub fn default_worker() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| {
            p.parent()
                .map(|d| d.join(pme_import::uninstall::WORKER_FILE))
        })
        .unwrap_or_else(|| PathBuf::from(pme_import::uninstall::WORKER_FILE))
}

pub const DEFAULT_TOKEN_TTL: i64 = 15 * 60;
pub const DEFAULT_SESSION_TTL: i64 = 15 * 60;
/// A-I03.
pub const DEFAULT_CREDENTIAL_VALIDITY: i64 = 30 * 24 * 3600;

#[derive(Debug, Clone)]
pub struct HubOptions {
    /// Pairing token validity in seconds (A-L01).
    pub token_ttl: i64,
    /// Access token validity in seconds (proposal N6).
    pub session_ttl: i64,
    pub credential_validity: i64,
    /// Pairing presentations accepted per source address per minute (A-I02 rate limit).
    pub pair_attempts_per_minute: usize,
    /// The `pme_worker` executable for metadata reading. `None`: next to the running program.
    pub worker: Option<PathBuf>,
    pub import: ImportOptions,
    /// Refuse offers while no qualifying Interim_Backup and no backup key exist (PR-1, 02-A11).
    /// Only tests of the earlier increments turn it off.
    pub require_interim_backup: bool,
}

impl Default for HubOptions {
    fn default() -> HubOptions {
        HubOptions {
            token_ttl: DEFAULT_TOKEN_TTL,
            session_ttl: DEFAULT_SESSION_TTL,
            credential_validity: DEFAULT_CREDENTIAL_VALIDITY,
            pair_attempts_per_minute: 10,
            worker: None,
            import: ImportOptions::default(),
            require_interim_backup: true,
        }
    }
}

#[derive(Debug)]
pub enum HubError {
    Catalog(pme_catalog::Error),
    Identity(pme_identity::Error),
    Io(std::io::Error),
    Import(pme_import::Error),
    /// The Hub data folder can be read by other users (Unix). The Hub does not start.
    FolderTooOpen {
        mode: u32,
    },
}

impl std::fmt::Display for HubError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HubError::Catalog(e) => write!(f, "{e}"),
            HubError::Identity(e) => write!(f, "{e}"),
            HubError::Io(e) => write!(f, "{e}"),
            HubError::Import(e) => write!(f, "{e}"),
            HubError::FolderTooOpen { mode } => write!(
                f,
                "the Hub data folder has mode {mode:o}; it must be accessible to its owner only (0700)"
            ),
        }
    }
}

impl std::error::Error for HubError {}

impl From<pme_catalog::Error> for HubError {
    fn from(e: pme_catalog::Error) -> HubError {
        HubError::Catalog(e)
    }
}
impl From<pme_identity::Error> for HubError {
    fn from(e: pme_identity::Error) -> HubError {
        HubError::Identity(e)
    }
}
impl From<std::io::Error> for HubError {
    fn from(e: std::io::Error) -> HubError {
        HubError::Io(e)
    }
}

/// What a request needs (node-trust section 4.3, Device row).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Read,
    Sync,
    Ingest,
}

fn role_allows(roles: &str, scope: Scope) -> bool {
    match roles {
        "device" => matches!(scope, Scope::Read | Scope::Sync | Scope::Ingest),
        _ => false,
    }
}

pub(crate) struct SessionEntry {
    device_id: String,
    fingerprint: String,
    expires_at: i64,
    /// The Device fetched the Tombstones in this session (needed to finish reconciliation).
    pub(crate) tombstones_fetched: bool,
}

pub(crate) struct State {
    /// The Hub's library (S8): its Catalog writer, store and sandboxed metadata reader.
    pub(crate) library: Importer,
    pub(crate) sessions: HashMap<String, SessionEntry>,
    pair_attempts: HashMap<IpAddr, VecDeque<i64>>,
    /// Open connections by id: the key fingerprint and a signal that ends the connection.
    conns: HashMap<u64, (String, Arc<tokio::sync::Notify>)>,
}

pub(crate) struct Inner {
    pub(crate) fingerprint: Fingerprint,
    /// The Hub data folder.
    pub(crate) dir: PathBuf,
    /// KI, for signing Protection_Receipts.
    pub(crate) identity: Identity,
    /// The Hub's X25519 key: receives KB from a Device and, derived, wraps KB at rest (K1-3, K1-4).
    pub(crate) seal: pme_keys::SealKey,
    /// One Interim_Backup run at a time.
    /// One backup run or verify at a time; holds the digest of the last run index written by
    /// this process, so a run with nothing new writes no index.
    pub(crate) backup_lock: Mutex<Option<String>>,
    /// `ingest-staging/` in the Hub folder: one file per operation until it is committed.
    pub(crate) staging: PathBuf,
    pub(crate) tls: Arc<rustls::ServerConfig>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) opts: HubOptions,
    state: Mutex<State>,
    next_conn: AtomicU64,
}

/// The issued pairing code and what the administrator shows next to it.
#[derive(Debug, Clone)]
pub struct IssuedCode {
    pub code: String,
    pub token_id: String,
    pub expires_at: i64,
    pub hub: Fingerprint,
}

/// A connection after the TLS handshake: the key it was made with.
pub(crate) struct Conn {
    pub(crate) id: u64,
    pub(crate) fingerprint: String,
    pub(crate) spki: Vec<u8>,
    pub(crate) peer: SocketAddr,
}

/// A response to send: HTTP status and JSON body.
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: String,
}

pub(crate) fn json<T: serde::Serialize>(status: u16, v: &T) -> Reply {
    Reply {
        status,
        body: serde_json::to_string(v).unwrap_or_else(|_| "{}".into()),
    }
}

pub(crate) fn refusal(status: u16, why: &str) -> Reply {
    json(
        status,
        &Refusal {
            protocol: PROTOCOL_VERSION,
            reason: why.to_string(),
        },
    )
}

pub(crate) fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    // The operating system random source (D7). A failure here means no secure randomness: the
    // Hub must not continue with a predictable token.
    getrandom::fill(&mut b).expect("operating system random source");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn decode_hex(s: &str, len: usize) -> Option<Vec<u8>> {
    if s.len() != len * 2 {
        return None;
    }
    (0..len)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok())
        .collect()
}

#[derive(Clone)]
pub struct Hub {
    pub(crate) inner: Arc<Inner>,
}

#[cfg(unix)]
fn prepare_folder(dir: &Path) -> Result<(), HubError> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    if !dir.exists() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    let mode = std::fs::metadata(dir)?.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(HubError::FolderTooOpen { mode });
    }
    Ok(())
}

#[cfg(not(unix))]
fn prepare_folder(dir: &Path) -> Result<(), HubError> {
    std::fs::create_dir_all(dir)?;
    Ok(())
}

impl Hub {
    /// Opens the Hub at `dir` (created when new): `identity.key` and the library (`catalog.db`,
    /// `originals/`, the sandboxed worker). Holds the single Catalog writer until dropped.
    pub fn open(dir: &Path, clock: Arc<dyn Clock>, opts: HubOptions) -> Result<Hub, HubError> {
        prepare_folder(dir)?;
        let (identity, _, _) = pme_identity::load_or_create(&dir.join("identity.key"))?;
        let worker = opts.worker.clone().unwrap_or_else(default_worker);
        let library =
            Importer::open(dir, &worker, opts.import.clone()).map_err(HubError::Import)?;
        std::fs::create_dir_all(dir.join(STAGING))?;
        let seal = match pme_identity::load_secret(&dir.join(SEAL_KEY))? {
            Some((b, _)) => pme_keys::SealKey::from_secret(
                b.as_slice()
                    .try_into()
                    .map_err(|_| HubError::Identity(pme_identity::Error::BadKeyFile))?,
            ),
            None => {
                let k = pme_keys::SealKey::generate();
                pme_identity::save_secret(&dir.join(SEAL_KEY), k.secret_bytes(), false)?;
                k
            }
        };
        Hub::from_parts(identity, seal, dir, library, dir.join(STAGING), clock, opts)
    }

    #[allow(clippy::too_many_arguments)]
    fn from_parts(
        identity: Identity,
        seal: pme_keys::SealKey,
        dir: &Path,
        library: Importer,
        staging: PathBuf,
        clock: Arc<dyn Clock>,
        opts: HubOptions,
    ) -> Result<Hub, HubError> {
        let tls = pme_link::tls::server_config(&identity)?;
        Ok(Hub {
            inner: Arc::new(Inner {
                fingerprint: identity.fingerprint(),
                dir: dir.to_path_buf(),
                identity,
                seal,
                backup_lock: Mutex::new(None),
                tls,
                clock,
                opts,
                staging,
                state: Mutex::new(State {
                    library,
                    sessions: HashMap::new(),
                    pair_attempts: HashMap::new(),
                    conns: HashMap::new(),
                }),
                next_conn: AtomicU64::new(1),
            }),
        })
    }

    /// The Hub identity fingerprint, as shown with every pairing code.
    pub fn fingerprint(&self) -> Fingerprint {
        self.inner.fingerprint
    }

    /// Runs `f` with read access to the Catalog (the writer type carries the read methods).
    pub fn read<T>(&self, f: impl FnOnce(&CatalogWriter) -> T) -> T {
        f(self.inner.lock().library.catalog())
    }

    /// Number of access tokens currently held in memory.
    pub fn live_sessions(&self) -> usize {
        self.inner.lock().sessions.len()
    }

    /// Number of open connections.
    pub fn open_connections(&self) -> usize {
        self.inner.lock().conns.len()
    }

    // ---- administration (ceremony steps 1, 6 to 9; revocation) -----------------------------

    /// Step 1: issues a one-time pairing code for the Device role.
    pub fn start_pairing(&self, actor: &str) -> Result<IssuedCode, HubError> {
        let mut token_id = [0u8; 8];
        let mut secret = [0u8; 16];
        getrandom::fill(&mut token_id).map_err(|e| std::io::Error::other(e.to_string()))?;
        getrandom::fill(&mut secret).map_err(|e| std::io::Error::other(e.to_string()))?;
        let code = PairingCode {
            token_id,
            secret,
            hub: self.inner.fingerprint,
        };
        let now = self.inner.clock.now();
        let expires_at = now + self.inner.opts.token_ttl;
        self.inner
            .lock()
            .library
            .catalog_mut()
            .issue_pairing_token(&NewPairingToken {
                token_id: &code.token_id_hex(),
                secret_hash: &PairingCode::secret_digest_hex(&secret),
                roles: "device",
                issued_by: actor,
                issued_at: now,
                expires_at,
            })?;
        Ok(IssuedCode {
            code: code.encode(),
            token_id: code.token_id_hex(),
            expires_at,
            hub: self.inner.fingerprint,
        })
    }

    /// Entries waiting for confirmation. Entries past their deadline are Rejected first.
    pub fn pending(&self) -> Result<Vec<DeviceRecord>, HubError> {
        let now = self.inner.clock.now();
        let mut st = self.inner.lock();
        st.library.catalog_mut().expire_enrollments("hub", now)?;
        Ok(st
            .library
            .catalog_mut()
            .list_devices()?
            .into_iter()
            .filter(|d| d.state == DeviceState::Enrolling)
            .collect())
    }

    pub fn devices(&self) -> Result<Vec<DeviceRecord>, HubError> {
        Ok(self.inner.lock().library.catalog_mut().list_devices()?)
    }

    /// Steps 8 and 9: the user confirmed that the fingerprints match.
    pub fn confirm(&self, device_id: &str, actor: &str) -> Result<ConfirmResult, HubError> {
        let now = self.inner.clock.now();
        let validity = self.inner.opts.credential_validity;
        Ok(self
            .inner
            .lock()
            .library
            .catalog_mut()
            .confirm_device(device_id, actor, now, validity)?)
    }

    pub fn reject(&self, device_id: &str, actor: &str) -> Result<(), HubError> {
        let now = self.inner.clock.now();
        Ok(self.inner.lock().library.catalog_mut().reject_device(
            device_id,
            actor,
            "declined-at-hub",
            now,
        )?)
    }

    /// `RevokeDeviceCommand`. Commits the registry change, then voids every access token of the
    /// Device and ends its open connections (device-identity 6.2). Returns the list version.
    pub fn revoke(
        &self,
        device_id: &str,
        why: RevocationReason,
        actor: &str,
    ) -> Result<u64, HubError> {
        let now = self.inner.clock.now();
        let mut st = self.inner.lock();
        let rec = st.library.catalog_mut().device(device_id)?;
        let version = st
            .library
            .catalog_mut()
            .revoke_device(device_id, actor, why, now)?;
        st.sessions.retain(|_, s| s.device_id != device_id);
        if let Some(rec) = rec {
            for (fp, signal) in st.conns.values() {
                if *fp == rec.fingerprint {
                    signal.notify_one();
                }
            }
        }
        Ok(version)
    }
}

impl Inner {
    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        // A panic while holding the lock leaves the registry in the database consistent (every
        // change is one transaction), so the in-memory part is used as it is.
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(crate) fn audit_refusal(
        &self,
        st: &mut State,
        subject: &str,
        peer: SocketAddr,
        what: &str,
        why: &str,
    ) {
        // If even the audit write fails the request is still refused.
        let _ =
            st.library
                .catalog_mut()
                .record_access_refusal(subject, &peer.to_string(), what, why);
    }

    /// Audits a connection that failed before a key was known.
    pub(crate) fn refuse_handshake(&self, peer: SocketAddr, why: &str) {
        let mut st = self.lock();
        self.audit_refusal(&mut st, "none", peer, "handshake", why);
    }

    /// The decision right after the handshake (device-identity section 5, first row). A key in
    /// the registry, in any state, may talk to the Hub so it can be told its state; an unknown key
    /// is let in only while a pairing token is open, and only pairing is served to it.
    pub(crate) fn admit(
        &self,
        fingerprint: &Fingerprint,
        spki: Vec<u8>,
        peer: SocketAddr,
    ) -> Option<(Conn, Arc<tokio::sync::Notify>)> {
        let now = self.clock.now();
        let fp = fingerprint.to_hex();
        let mut st = self.lock();
        let known = st
            .library
            .catalog_mut()
            .device_by_fingerprint(&fp)
            .ok()
            .flatten()
            .is_some();
        let pairing_open = st
            .library
            .catalog_mut()
            .open_pairing_tokens(now)
            .unwrap_or(0)
            > 0;
        if !known && !pairing_open {
            self.audit_refusal(&mut st, &fp, peer, "connect", "unknown-device");
            return None;
        }
        let id = self.next_conn.fetch_add(1, Ordering::SeqCst);
        let signal = Arc::new(tokio::sync::Notify::new());
        st.conns.insert(id, (fp.clone(), signal.clone()));
        Some((
            Conn {
                id,
                fingerprint: fp,
                spki,
                peer,
            },
            signal,
        ))
    }

    pub(crate) fn closed(&self, conn: &Conn) {
        self.lock().conns.remove(&conn.id);
    }

    /// Parses a JSON body that must carry this protocol version.
    pub(crate) fn parse<T: DeserializeOwned>(
        &self,
        st: &mut State,
        conn: &Conn,
        what: &str,
        body: &[u8],
    ) -> Result<T, Reply> {
        let value: serde_json::Value = match serde_json::from_slice(body) {
            Ok(v) => v,
            Err(_) => {
                self.audit_refusal(st, &conn.fingerprint, conn.peer, what, "bad-request");
                return Err(refusal(400, reason::BAD_REQUEST));
            }
        };
        if value.get("protocol").and_then(|p| p.as_u64()) != Some(PROTOCOL_VERSION as u64) {
            self.audit_refusal(st, &conn.fingerprint, conn.peer, what, "protocol-version");
            return Err(refusal(400, reason::PROTOCOL));
        }
        serde_json::from_value(value).map_err(|_| {
            self.audit_refusal(st, &conn.fingerprint, conn.peer, what, "bad-request");
            refusal(400, reason::BAD_REQUEST)
        })
    }

    pub(crate) fn device_of(&self, st: &State, conn: &Conn) -> Option<DeviceRecord> {
        st.library
            .catalog()
            .device_by_fingerprint(&conn.fingerprint)
            .ok()
            .flatten()
    }

    /// Routes one request. `bearer` is the access token from the Authorization header.
    pub(crate) fn handle(
        &self,
        conn: &Conn,
        method: &str,
        path: &str,
        query: Option<&str>,
        bearer: Option<&str>,
        body: &[u8],
    ) -> Reply {
        use pme_link::protocol::path as p;
        let shown: String = path.chars().take(200).collect();
        let what = format!("{method} {shown}");
        match (method, path) {
            ("POST", p::PAIR) => self.pair(conn, &what, body),
            ("POST", p::PAIR_STATUS) => self.pair_status(conn, &what, body),
            ("POST", p::SESSION) => self.session(conn, &what, body),
            ("GET", p::MANIFEST) => self.manifest(conn, &what, bearer, query),
            ("GET", p::TOMBSTONES) => self.tombstones(conn, &what, bearer),
            ("POST", p::CHECKPOINT) => self.checkpoint(conn, &what, bearer, body),
            ("GET", p::BACKUP) => self.backup_info(conn, &what, bearer),
            ("POST", p::BACKUP_KEY) => self.set_backup_key(conn, &what, bearer, body),
            ("GET", p::RECEIPTS) => self.receipts(conn, &what, bearer, query),
            ("POST", p::INGEST) => self.offer(conn, &what, bearer, body),
            ("GET", x) if x.starts_with("/v1/ingest/") => {
                self.ingest_status(conn, &what, bearer, &x["/v1/ingest/".len()..])
            }
            ("PUT", x) if x.starts_with("/v1/ingest/") => match parse_chunk_path(x) {
                Some((op, n)) => self.chunk(conn, &what, bearer, op, n, body),
                None => {
                    let mut st = self.lock();
                    self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, &what, "bad-request");
                    refusal(400, reason::BAD_REQUEST)
                }
            },
            ("GET", x) if x.starts_with("/v1/objects/") && x.len() > "/v1/objects/".len() => {
                self.stub(conn, &what, bearer, Scope::Read)
            }
            _ => {
                let mut st = self.lock();
                self.audit_refusal(
                    &mut st,
                    &conn.fingerprint,
                    conn.peer,
                    &what,
                    "no-such-endpoint",
                );
                refusal(404, reason::REFUSED)
            }
        }
    }

    fn rate_limited(&self, st: &mut State, peer: SocketAddr, now: i64) -> bool {
        let q = st.pair_attempts.entry(peer.ip()).or_default();
        while q.front().is_some_and(|t| *t <= now - 60) {
            q.pop_front();
        }
        if q.len() >= self.opts.pair_attempts_per_minute {
            return true;
        }
        q.push_back(now);
        false
    }

    /// Ceremony step 5.
    fn pair(&self, conn: &Conn, what: &str, body: &[u8]) -> Reply {
        let now = self.clock.now();
        let mut st = self.lock();
        if self.rate_limited(&mut st, conn.peer, now) {
            self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "rate-limited");
            return refusal(429, reason::RATE_LIMITED);
        }
        let req: PairRequest = match self.parse(&mut st, conn, what, body) {
            Ok(r) => r,
            Err(reply) => return reply,
        };
        let (Some(_), Some(secret)) = (decode_hex(&req.token_id, 8), decode_hex(&req.secret, 16))
        else {
            self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "bad-request");
            return refusal(400, reason::BAD_REQUEST);
        };
        let result = st
            .library
            .catalog_mut()
            .present_pairing_token(&Presentation {
                token_id: &req.token_id.to_ascii_lowercase(),
                secret_hash: &PairingCode::secret_digest_hex(&secret),
                fingerprint: &conn.fingerprint,
                public_key: &conn.spki,
                display_name: &req.name,
                key_protection: &req.key_protection,
                device_class: &req.device_class,
                peer: &conn.peer.to_string(),
                now,
            });
        match result {
            Ok(PresentResult::Enrolling { device_id }) => {
                let confirm_by = st
                    .library
                    .catalog_mut()
                    .device(&device_id)
                    .ok()
                    .flatten()
                    .map(|d| d.confirm_by)
                    .unwrap_or(now);
                json(
                    202,
                    &PairResponse {
                        protocol: PROTOCOL_VERSION,
                        device_id,
                        state: PairState::Enrolling,
                        confirm_by,
                    },
                )
            }
            // Audited by the Catalog with the precise reason; the Device gets one code.
            Ok(PresentResult::Refused(_)) => refusal(403, reason::TOKEN_REFUSED),
            Err(_) => refusal(500, reason::REFUSED),
        }
    }

    fn issue_session(&self, st: &mut State, rec: &DeviceRecord, now: i64) -> Option<SessionGrant> {
        let credential_expires_at = st
            .library
            .catalog_mut()
            .renew_credential(&rec.device_id, now, self.opts.credential_validity)
            .ok()?;
        st.sessions.retain(|_, s| s.expires_at > now);
        let token = random_hex(32);
        let session_id = random_hex(16);
        let expires_at = now + self.opts.session_ttl;
        st.sessions.insert(
            token.clone(),
            SessionEntry {
                device_id: rec.device_id.clone(),
                fingerprint: rec.fingerprint.clone(),
                expires_at,
                tombstones_fetched: false,
            },
        );
        // Offline time is measured at every session start (deletion-lifecycle 3.3).
        let reconcile_required = self.offline_check(st, rec, now);
        Some(SessionGrant {
            protocol: PROTOCOL_VERSION,
            device_id: rec.device_id.clone(),
            session_id,
            access_token: token,
            expires_at,
            credential_expires_at,
            revocation_list_version: st
                .library
                .catalog_mut()
                .revocation_list_version()
                .unwrap_or(0),
            checkpoint: rec.checkpoint_seq,
            reconcile_required,
        })
    }

    fn pair_status(&self, conn: &Conn, what: &str, body: &[u8]) -> Reply {
        let now = self.clock.now();
        let mut st = self.lock();
        if let Err(reply) =
            self.parse::<pme_link::protocol::StatusRequest>(&mut st, conn, what, body)
        {
            return reply;
        }
        let Some(mut rec) = self.device_of(&st, conn) else {
            self.audit_refusal(
                &mut st,
                &conn.fingerprint,
                conn.peer,
                what,
                "unknown-device",
            );
            return refusal(403, reason::REFUSED);
        };
        if rec.state == DeviceState::Enrolling && now >= rec.confirm_by {
            let _ = st.library.catalog_mut().expire_enrollments("hub", now);
            rec.state = DeviceState::Rejected;
        }
        let (state, session) = match rec.state {
            DeviceState::Enrolling => (PairState::Enrolling, None),
            DeviceState::Rejected => (PairState::Rejected, None),
            DeviceState::Revoked => {
                self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "revoked");
                return refusal(403, reason::REVOKED);
            }
            DeviceState::Active => match self.issue_session(&mut st, &rec, now) {
                Some(g) => (PairState::Active, Some(g)),
                None => return refusal(500, reason::REFUSED),
            },
        };
        json(
            200,
            &PairStatus {
                protocol: PROTOCOL_VERSION,
                device_id: rec.device_id,
                state,
                session,
            },
        )
    }

    /// Session start: registry state Active, then credential renewal and a new access token.
    fn session(&self, conn: &Conn, what: &str, body: &[u8]) -> Reply {
        let now = self.clock.now();
        let mut st = self.lock();
        if let Err(reply) =
            self.parse::<pme_link::protocol::StatusRequest>(&mut st, conn, what, body)
        {
            return reply;
        }
        let rec = self.device_of(&st, conn);
        match rec.as_ref().map(|r| r.state) {
            Some(DeviceState::Active) => {
                let rec = rec.unwrap_or_else(|| unreachable!());
                match self.issue_session(&mut st, &rec, now) {
                    Some(g) => json(200, &g),
                    None => refusal(500, reason::REFUSED),
                }
            }
            Some(DeviceState::Revoked) => {
                self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "revoked");
                refusal(403, reason::REVOKED)
            }
            Some(_) => {
                self.audit_refusal(&mut st, &conn.fingerprint, conn.peer, what, "not-active");
                refusal(403, reason::REFUSED)
            }
            None => {
                self.audit_refusal(
                    &mut st,
                    &conn.fingerprint,
                    conn.peer,
                    what,
                    "unknown-device",
                );
                refusal(403, reason::REFUSED)
            }
        }
    }

    /// The checks of device-identity section 5 for a request, in order: registry entry, state
    /// Active, access token present, known, unexpired and bound to this key and Device, scope.
    pub(crate) fn authorize(
        &self,
        st: &mut State,
        conn: &Conn,
        what: &str,
        bearer: Option<&str>,
        scope: Scope,
    ) -> Result<(DeviceRecord, String), Reply> {
        let now = self.clock.now();
        let deny = |st: &mut State, status: u16, code: &str, why: &str| {
            self.audit_refusal(st, &conn.fingerprint, conn.peer, what, why);
            Err(refusal(status, code))
        };
        let Some(rec) = self.device_of(st, conn) else {
            return deny(st, 403, reason::REFUSED, "unknown-device");
        };
        match rec.state {
            DeviceState::Active => {}
            DeviceState::Revoked => {
                st.sessions.retain(|_, s| s.device_id != rec.device_id);
                return deny(st, 403, reason::REVOKED, "revoked");
            }
            _ => return deny(st, 403, reason::REFUSED, "not-active"),
        }
        let Some(token) = bearer else {
            return deny(st, 401, reason::NO_TOKEN, "no-access-token");
        };
        let Some((expires_at, bound_fp, bound_device)) = st
            .sessions
            .get(token)
            .map(|e| (e.expires_at, e.fingerprint.clone(), e.device_id.clone()))
        else {
            return deny(st, 401, reason::REFUSED, "unknown-access-token");
        };
        if expires_at <= now {
            st.sessions.remove(token);
            return deny(st, 401, reason::TOKEN_EXPIRED, "access-token-expired");
        }
        if bound_fp != conn.fingerprint || bound_device != rec.device_id {
            return deny(
                st,
                401,
                reason::REFUSED,
                "access-token-bound-to-another-key",
            );
        }
        if !role_allows(&rec.roles, scope) {
            return deny(st, 403, reason::SCOPE, "out-of-scope");
        }
        Ok((rec, token.to_string()))
    }

    /// The 02.1 manifest, object and ingest endpoints: every check, then "not yet".
    fn stub(&self, conn: &Conn, what: &str, bearer: Option<&str>, scope: Scope) -> Reply {
        let mut st = self.lock();
        if let Err(reply) = self.authorize(&mut st, conn, what, bearer, scope) {
            return reply;
        }
        // Object download stays a stub in 02.2 (S17).
        json(
            501,
            &NotYet {
                protocol: PROTOCOL_VERSION,
                status: "not_implemented".into(),
                increment: "02.2".into(),
            },
        )
    }
}

/// A request body over the limit is refused and audited.
pub(crate) fn too_large(inner: &Inner, conn: &Conn, method: &str, path: &str) -> Reply {
    let shown: String = path.chars().take(200).collect();
    let mut st = inner.lock();
    inner.audit_refusal(
        &mut st,
        &conn.fingerprint,
        conn.peer,
        &format!("{method} {shown}"),
        "body-too-large",
    );
    refusal(413, reason::BAD_REQUEST)
}

/// A handler that panicked: the request fails, the Hub keeps running.
pub(crate) fn internal_error() -> Reply {
    refusal(500, reason::REFUSED)
}
