//! The Device side client: one pinned TLS connection to the Hub, used through blocking calls. It
//! runs its own single-thread runtime, so callers (the app binding, tests) need no async code.

use crate::code::CodeError;
use crate::protocol::{
    CheckpointAnswer, CheckpointRequest, IngestOffer, IngestStatus, MAX_BODY, MAX_MANIFEST_BODY,
    Manifest, NotYet, PROTOCOL_VERSION, PairRequest, PairResponse, PairStatus, Refusal,
    SessionGrant, StatusRequest, Tombstones, path,
};
use crate::tls::{HUB_SERVER_NAME, PinnedHub, client_config};
use hyper::body::{Bytes, Frame, Incoming};
use hyper::client::conn::http1::SendRequest;
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use pme_identity::{Fingerprint, Identity};
use rustls::pki_types::ServerName;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub enum LinkError {
    Io(std::io::Error),
    /// The Hub presented a key other than the pinned one: "this is not the Hub you meant".
    NotTheHub,
    Timeout,
    /// The Hub refused the request with this HTTP status and reason code.
    Refused {
        status: u16,
        reason: String,
    },
    /// The Hub's entry for this Device is Revoked. Local credentials were removed.
    Revoked,
    Protocol(String),
    Code(CodeError),
    Identity(pme_identity::Error),
    NotPaired,
    AlreadyPaired,
    NoPairingInProgress,
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinkError::Io(e) => write!(f, "cannot reach the Hub: {e}"),
            LinkError::NotTheHub => write!(
                f,
                "this is not the Hub you meant: its key does not match the pairing code"
            ),
            LinkError::Timeout => write!(f, "the Hub did not answer in time"),
            LinkError::Refused { status, reason } => {
                write!(f, "the Hub refused the request ({status}, {reason})")
            }
            LinkError::Revoked => write!(f, "this device was revoked at the Hub"),
            LinkError::Protocol(e) => write!(f, "unexpected answer from the Hub: {e}"),
            LinkError::Code(e) => write!(f, "{e}"),
            LinkError::Identity(e) => write!(f, "{e}"),
            LinkError::NotPaired => write!(f, "this device is not paired with a Hub"),
            LinkError::AlreadyPaired => write!(f, "this device is already paired with a Hub"),
            LinkError::NoPairingInProgress => write!(f, "no pairing is in progress"),
        }
    }
}

impl std::error::Error for LinkError {}

impl From<std::io::Error> for LinkError {
    fn from(e: std::io::Error) -> LinkError {
        LinkError::Io(e)
    }
}

impl From<pme_identity::Error> for LinkError {
    fn from(e: pme_identity::Error) -> LinkError {
        LinkError::Identity(e)
    }
}

impl From<CodeError> for LinkError {
    fn from(e: CodeError) -> LinkError {
        LinkError::Code(e)
    }
}

/// Reads a body up to `limit` bytes. A longer body is an error, not a truncation.
pub async fn read_body(mut body: Incoming, limit: usize) -> std::io::Result<Vec<u8>> {
    use hyper::body::Body;
    let mut out = Vec::new();
    while let Some(frame) =
        std::future::poll_fn(|cx| std::pin::Pin::new(&mut body).poll_frame(cx)).await
    {
        let frame = frame.map_err(std::io::Error::other)?;
        if let Ok(data) = frame.into_data() {
            if out.len() + data.len() > limit {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "body too large",
                ));
            }
            out.extend_from_slice(&data);
        }
    }
    Ok(out)
}

/// A request body of raw bytes (JSON text or a chunk), sent in one frame.
pub struct RawBody(Option<Bytes>);

impl RawBody {
    pub fn new(bytes: Vec<u8>) -> RawBody {
        RawBody(Some(Bytes::from(bytes)))
    }
}

impl hyper::body::Body for RawBody {
    type Data = Bytes;
    type Error = std::convert::Infallible;

    fn poll_frame(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        std::task::Poll::Ready(self.0.take().map(|b| Ok(Frame::data(b))))
    }

    fn is_end_stream(&self) -> bool {
        self.0.is_none()
    }

    fn size_hint(&self) -> hyper::body::SizeHint {
        hyper::body::SizeHint::with_exact(self.0.as_ref().map(|b| b.len() as u64).unwrap_or(0))
    }
}

/// An HTTP answer: status and body bytes.
#[derive(Debug, Clone)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Answer {
    fn refusal(&self) -> LinkError {
        let reason = serde_json::from_slice::<Refusal>(&self.body)
            .map(|r| r.reason)
            .unwrap_or_else(|_| "unknown".into());
        if reason == crate::protocol::reason::REVOKED {
            return LinkError::Revoked;
        }
        LinkError::Refused {
            status: self.status,
            reason,
        }
    }

    /// Parses a 2xx JSON answer, or turns any other answer into a refusal.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, LinkError> {
        if !(200..300).contains(&self.status) {
            return Err(self.refusal());
        }
        serde_json::from_slice(&self.body).map_err(|e| LinkError::Protocol(e.to_string()))
    }
}

/// A connection to one Hub, pinned to its fingerprint and authenticated with one identity.
pub struct HubClient {
    rt: tokio::runtime::Runtime,
    address: String,
    config: Arc<rustls::ClientConfig>,
    pin: Arc<PinnedHub>,
    sender: Option<SendRequest<RawBody>>,
}

impl HubClient {
    pub fn new(
        address: &str,
        identity: &Identity,
        hub: Fingerprint,
    ) -> Result<HubClient, LinkError> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()?;
        let (config, pin) = client_config(identity, hub)?;
        Ok(HubClient {
            rt,
            address: address.to_string(),
            config,
            pin,
            sender: None,
        })
    }

    async fn open(
        address: String,
        config: Arc<rustls::ClientConfig>,
        pin: Arc<PinnedHub>,
    ) -> Result<SendRequest<RawBody>, LinkError> {
        let tcp = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(&address))
            .await
            .map_err(|_| LinkError::Timeout)??;
        tcp.set_nodelay(true)?;
        let name = ServerName::try_from(HUB_SERVER_NAME)
            .map_err(|e| LinkError::Protocol(e.to_string()))?;
        let tls = match tokio::time::timeout(
            CONNECT_TIMEOUT,
            TlsConnector::from(config).connect(name, tcp),
        )
        .await
        {
            Err(_) => return Err(LinkError::Timeout),
            Ok(Err(_)) if pin.saw_mismatch() => return Err(LinkError::NotTheHub),
            Ok(Err(e)) => return Err(LinkError::Io(e)),
            Ok(Ok(s)) => s,
        };
        let (sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(tls))
            .await
            .map_err(|e| LinkError::Protocol(e.to_string()))?;
        tokio::spawn(async move {
            let _ = conn.await;
        });
        Ok(sender)
    }

    /// Opens the TLS connection now (otherwise the first request does).
    pub fn connect(&mut self) -> Result<(), LinkError> {
        if self.sender.as_ref().is_some_and(|s| !s.is_closed()) {
            return Ok(());
        }
        let fut = HubClient::open(self.address.clone(), self.config.clone(), self.pin.clone());
        self.sender = Some(self.rt.block_on(fut)?);
        Ok(())
    }

    /// Drops the connection. The next request opens a new one.
    pub fn disconnect(&mut self) {
        self.sender = None;
    }

    /// One request with a JSON body (or none), opening the connection first when needed.
    pub fn request(
        &mut self,
        method: Method,
        uri: &str,
        bearer: Option<&str>,
        body: Option<String>,
    ) -> Result<Answer, LinkError> {
        let json = body.is_some();
        self.send(
            method,
            uri,
            bearer,
            body.map(String::into_bytes),
            json,
            MAX_BODY,
        )
    }

    fn send(
        &mut self,
        method: Method,
        uri: &str,
        bearer: Option<&str>,
        body: Option<Vec<u8>>,
        json: bool,
        limit: usize,
    ) -> Result<Answer, LinkError> {
        self.connect()?;
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("host", HUB_SERVER_NAME);
        if let Some(t) = bearer {
            builder = builder.header("authorization", format!("Bearer {t}"));
        }
        if json {
            builder = builder.header("content-type", "application/json");
        } else if body.is_some() {
            builder = builder.header("content-type", "application/octet-stream");
        }
        let req = builder
            .body(RawBody::new(body.unwrap_or_default()))
            .map_err(|e| LinkError::Protocol(e.to_string()))?;
        let sender = self.sender.as_mut().ok_or(LinkError::NotPaired)?;
        let result = self.rt.block_on(async {
            tokio::time::timeout(REQUEST_TIMEOUT, async {
                sender
                    .ready()
                    .await
                    .map_err(|e| LinkError::Protocol(e.to_string()))?;
                let resp = sender
                    .send_request(req)
                    .await
                    .map_err(|e| LinkError::Io(std::io::Error::other(e)))?;
                let status = resp.status().as_u16();
                let body = read_body(resp.into_body(), limit).await?;
                Ok::<_, LinkError>(Answer { status, body })
            })
            .await
            .map_err(|_| LinkError::Timeout)?
        });
        if result.is_err() {
            self.sender = None;
        }
        result
    }

    fn post<T: Serialize>(&mut self, uri: &str, msg: &T) -> Result<Answer, LinkError> {
        let body = serde_json::to_string(msg).map_err(|e| LinkError::Protocol(e.to_string()))?;
        self.request(Method::POST, uri, None, Some(body))
    }

    /// Ceremony step 5: presents the token over the pinned channel.
    pub fn pair(&mut self, req: &PairRequest) -> Result<PairResponse, LinkError> {
        self.post(path::PAIR, req)?.json()
    }

    pub fn pair_status(&mut self) -> Result<PairStatus, LinkError> {
        self.post(
            path::PAIR_STATUS,
            &StatusRequest {
                protocol: PROTOCOL_VERSION,
            },
        )?
        .json()
    }

    /// Starts a session: the Hub renews the credential and issues an access token.
    pub fn start_session(&mut self) -> Result<SessionGrant, LinkError> {
        self.post(
            path::SESSION,
            &StatusRequest {
                protocol: PROTOCOL_VERSION,
            },
        )?
        .json()
    }

    /// Manifest changes after `after` (device-sync 1.2).
    pub fn manifest(&mut self, token: &str, after: u64) -> Result<Manifest, LinkError> {
        let uri = format!("{}?after={after}", path::MANIFEST);
        self.send(
            Method::GET,
            &uri,
            Some(token),
            None,
            false,
            MAX_MANIFEST_BODY,
        )?
        .json()
    }

    pub fn tombstones(&mut self, token: &str) -> Result<Tombstones, LinkError> {
        self.send(
            Method::GET,
            path::TOMBSTONES,
            Some(token),
            None,
            false,
            MAX_MANIFEST_BODY,
        )?
        .json()
    }

    /// Confirms that the Device applied every change up to `seq`.
    pub fn checkpoint(&mut self, token: &str, seq: u64) -> Result<CheckpointAnswer, LinkError> {
        let body = serde_json::to_string(&CheckpointRequest {
            protocol: PROTOCOL_VERSION,
            seq,
        })
        .map_err(|e| LinkError::Protocol(e.to_string()))?;
        self.request(Method::POST, path::CHECKPOINT, Some(token), Some(body))?
            .json()
    }

    /// Step 1: the offer. A known operation answers with its recorded state.
    pub fn offer(&mut self, token: &str, offer: &IngestOffer) -> Result<IngestStatus, LinkError> {
        let body = serde_json::to_vec(offer).map_err(|e| LinkError::Protocol(e.to_string()))?;
        self.send(
            Method::POST,
            path::INGEST,
            Some(token),
            Some(body),
            true,
            MAX_BODY,
        )?
        .json()
    }

    pub fn ingest_status(&mut self, token: &str, op_id: &str) -> Result<IngestStatus, LinkError> {
        let uri = format!("{}/{op_id}", path::INGEST);
        self.request(Method::GET, &uri, Some(token), None)?.json()
    }

    /// Sends chunk `index` of an operation as raw bytes.
    pub fn put_chunk(
        &mut self,
        token: &str,
        op_id: &str,
        index: u32,
        bytes: Vec<u8>,
    ) -> Result<IngestStatus, LinkError> {
        let uri = format!("{}/{op_id}/chunks/{index}", path::INGEST);
        self.send(Method::PUT, &uri, Some(token), Some(bytes), false, MAX_BODY)?
            .json()
    }

    pub fn object(&mut self, token: &str, hash: &str) -> Result<NotYet, LinkError> {
        let uri = format!("{}/{hash}", path::OBJECTS);
        self.request(Method::GET, &uri, Some(token), None)
            .and_then(|a| not_yet(&a))
    }
}

/// The 02.1 stubs answer 501 with a `NotYet` body once every check has passed.
fn not_yet(a: &Answer) -> Result<NotYet, LinkError> {
    if a.status == 501 {
        return serde_json::from_slice(&a.body).map_err(|e| LinkError::Protocol(e.to_string()));
    }
    Err(a.refusal())
}
