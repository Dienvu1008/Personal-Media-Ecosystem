//! The TLS server: accepts connections, runs the handshake, applies the registry decision, and
//! serves HTTP/1.1 requests through `Inner::handle`.

use crate::hub::{Hub, Inner};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::{TokioIo, TokioTimer};
use pme_link::protocol::{CHUNK_SIZE, MAX_BODY, MAX_OFFER_BODY};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const HEADER_TIMEOUT: Duration = Duration::from_secs(30);

fn short(e: &dyn std::fmt::Display) -> String {
    e.to_string().chars().take(160).collect()
}

async fn serve_one(inner: Arc<Inner>, tcp: TcpStream, peer: SocketAddr) {
    let _ = tcp.set_nodelay(true);
    let acceptor = TlsAcceptor::from(inner.tls.clone());
    let tls = match tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(tcp)).await {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => return inner.refuse_handshake(peer, &short(&e)),
        Err(_) => return inner.refuse_handshake(peer, "handshake-timeout"),
    };
    let Some((fp, spki)) = pme_link::tls::peer_fingerprint(tls.get_ref().1.peer_certificates())
    else {
        // Not reachable with a mandatory client certificate; kept as a closed door.
        return inner.refuse_handshake(peer, "no-client-certificate");
    };
    let Some((conn, signal)) = inner.admit(&fp, spki, peer) else {
        return;
    };
    let conn = Arc::new(conn);
    let svc_inner = inner.clone();
    let svc_conn = conn.clone();
    let service = service_fn(move |req: Request<Incoming>| {
        let inner = svc_inner.clone();
        let conn = svc_conn.clone();
        async move {
            let method = req.method().as_str().to_string();
            let path = req.uri().path().to_string();
            let query = req.uri().query().map(str::to_string);
            let bearer = req
                .headers()
                .get(hyper::header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(|v| v.trim().to_string());
            // Each route reads at most what it needs: a chunk, an offer, or a control message.
            let limit = match (method.as_str(), path.starts_with("/v1/ingest")) {
                ("PUT", true) => CHUNK_SIZE as usize,
                ("POST", true) => MAX_OFFER_BODY,
                _ => MAX_BODY,
            };
            let reply = match pme_link::client::read_body(req.into_body(), limit).await {
                // Registry and file work blocks, so it runs off the async threads.
                Ok(body) => {
                    let (inner, conn) = (inner.clone(), conn.clone());
                    tokio::task::spawn_blocking(move || {
                        inner.handle(
                            &conn,
                            &method,
                            &path,
                            query.as_deref(),
                            bearer.as_deref(),
                            &body,
                        )
                    })
                    .await
                    .unwrap_or_else(|_| crate::hub::internal_error())
                }
                Err(_) => crate::hub::too_large(&inner, &conn, &method, &path),
            };
            let resp = Response::builder()
                .status(reply.status)
                .header("content-type", "application/json")
                .body(reply.body)
                .unwrap_or_else(|_| Response::new(String::new()));
            Ok::<_, Infallible>(resp)
        }
    });
    let http = hyper::server::conn::http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_TIMEOUT)
        .serve_connection(TokioIo::new(tls), service);
    tokio::select! {
        _ = http => {}
        // Revocation ends the connection (device-identity 6.2, "invalidate existing sessions").
        _ = signal.notified() => {}
    }
    inner.closed(&conn);
}

impl Hub {
    /// Accepts connections until the listener fails.
    pub async fn serve(&self, listener: TcpListener) -> std::io::Result<()> {
        loop {
            let (tcp, peer) = listener.accept().await?;
            tokio::spawn(serve_one(self.inner.clone(), tcp, peer));
        }
    }
}

/// A Hub running on its own runtime, for the binary and for tests that use the blocking Device
/// client from another thread.
pub struct Running {
    pub address: SocketAddr,
    rt: Option<tokio::runtime::Runtime>,
}

impl Running {
    pub fn start(hub: Hub, listen: SocketAddr) -> std::io::Result<Running> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_io()
            .enable_time()
            .build()?;
        let listener = rt.block_on(TcpListener::bind(listen))?;
        let address = listener.local_addr()?;
        rt.spawn(async move {
            let _ = hub.serve(listener).await;
        });
        Ok(Running {
            address,
            rt: Some(rt),
        })
    }

    /// The runtime, for other tasks of the binary (the administration socket).
    pub fn runtime(&self) -> &tokio::runtime::Runtime {
        self.rt.as_ref().unwrap_or_else(|| unreachable!())
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(rt) = self.rt.take() {
            // Waits for the tasks to be dropped, so the Catalog writer is released on return.
            rt.shutdown_timeout(Duration::from_secs(5));
        }
    }
}
