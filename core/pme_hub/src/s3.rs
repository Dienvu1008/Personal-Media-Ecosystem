//! A small S3 client for the Interim_Backup (phase-02-3-proposal.md IB-7): path-style requests,
//! AWS Signature Version 4 with the payload hash signed, streaming bodies from and to files.
//! Only the calls the Interim_Backup needs. Plain HTTP only in 02.3: the objects are encrypted
//! before they leave the Hub and SigV4 never sends the secret, but the channel itself is not
//! encrypted (limitation, see the report).

use hmac::{Hmac, KeyInit, Mac};
use hyper::Request;
use hyper::body::{Bytes, Frame, Incoming};
use hyper_util::rt::TokioIo;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;
use tokio::net::TcpStream;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug)]
pub enum S3Error {
    Io(std::io::Error),
    /// The server answered with an error status; `code` is the S3 error code when given.
    Status {
        status: u16,
        code: String,
        message: String,
    },
    Config(String),
}

impl std::fmt::Display for S3Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            S3Error::Io(e) => write!(f, "S3 target: {e}"),
            S3Error::Status {
                status,
                code,
                message,
            } => {
                write!(f, "S3 target answered {status} {code}: {message}")
            }
            S3Error::Config(e) => write!(f, "S3 target: {e}"),
        }
    }
}

impl std::error::Error for S3Error {}

impl From<std::io::Error> for S3Error {
    fn from(e: std::io::Error) -> S3Error {
        S3Error::Io(e)
    }
}

/// Where the Interim_Backup goes and the credential used to write it.
#[derive(Clone)]
pub struct S3Config {
    /// `http://host:port`.
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
}

impl std::fmt::Debug for S3Config {
    // The secret key is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3Config")
            .field("endpoint", &self.endpoint)
            .field("bucket", &self.bucket)
            .field("access_key", &self.access_key)
            .finish_non_exhaustive()
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Standard base64 with padding (RFC 4648 section 4), for checksum headers.
pub fn base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut m = HmacSha256::new_from_slice(key).expect("HMAC takes any key length");
    m.update(data);
    m.finalize().into_bytes().to_vec()
}

/// RFC 3986 encoding as SigV4 wants it: unreserved characters kept, `/` kept when `path`.
pub fn uri_encode(s: &str, path: bool) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            b'/' if path => out.push('/'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The SigV4 `Authorization` header for one request.
///
/// `headers` are (lowercase name, value) and must include `host` and `x-amz-date`; all of them
/// are signed. `query` is (name, value), not yet encoded. `amz_date` is `YYYYMMDDTHHMMSSZ`.
#[allow(clippy::too_many_arguments)]
pub fn authorization(
    access_key: &str,
    secret_key: &str,
    region: &str,
    service: &str,
    method: &str,
    path: &str,
    query: &[(&str, &str)],
    headers: &[(String, String)],
    payload_sha256: &str,
    amz_date: &str,
) -> String {
    let mut q: Vec<(String, String)> = query
        .iter()
        .map(|(k, v)| (uri_encode(k, false), uri_encode(v, false)))
        .collect();
    q.sort();
    let canonical_query = q
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    let mut h: Vec<(String, String)> = headers
        .iter()
        .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    h.sort();
    let canonical_headers: String = h.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    let signed: String = h
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical = format!(
        "{method}\n{}\n{canonical_query}\n{canonical_headers}\n{signed}\n{payload_sha256}",
        uri_encode(path, true)
    );
    let date = &amz_date[..8];
    let scope = format!("{date}/{region}/{service}/aws4_request");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        hex(&Sha256::digest(canonical.as_bytes()))
    );
    let k = hmac(format!("AWS4{secret_key}").as_bytes(), date.as_bytes());
    let k = hmac(&k, region.as_bytes());
    let k = hmac(&k, service.as_bytes());
    let k = hmac(&k, b"aws4_request");
    let sig = hex(&hmac(&k, to_sign.as_bytes()));
    format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{scope}, SignedHeaders={signed}, Signature={sig}"
    )
}

/// Current time as `YYYYMMDDTHHMMSSZ` (UTC).
pub fn amz_now() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    amz_date(t)
}

/// Civil date of Unix seconds (H. Hinnant's algorithm).
pub fn amz_date(t: i64) -> String {
    let (days, secs) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

/// A request body: bytes, or a file streamed from disk.
pub enum Body {
    Empty,
    Bytes(Vec<u8>),
    File(std::fs::File, u64),
}

struct Wire(Option<Body>);

impl hyper::body::Body for Wire {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
        use std::task::Poll;
        match self.0.as_mut() {
            None | Some(Body::Empty) => Poll::Ready(None),
            Some(Body::Bytes(_)) => match self.0.take() {
                Some(Body::Bytes(b)) => Poll::Ready(Some(Ok(Frame::data(Bytes::from(b))))),
                _ => Poll::Ready(None),
            },
            Some(Body::File(f, _)) => {
                // A blocking read: the client runs on its own thread and runtime.
                let mut buf = vec![0u8; 1 << 20];
                match f.read(&mut buf) {
                    Ok(0) => {
                        self.0 = None;
                        Poll::Ready(None)
                    }
                    Ok(n) => {
                        buf.truncate(n);
                        Poll::Ready(Some(Ok(Frame::data(Bytes::from(buf)))))
                    }
                    Err(e) => Poll::Ready(Some(Err(e))),
                }
            }
        }
    }

    fn size_hint(&self) -> hyper::body::SizeHint {
        match &self.0 {
            None | Some(Body::Empty) => hyper::body::SizeHint::with_exact(0),
            Some(Body::Bytes(b)) => hyper::body::SizeHint::with_exact(b.len() as u64),
            Some(Body::File(_, n)) => hyper::body::SizeHint::with_exact(*n),
        }
    }
}

pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    /// The body, unless it was written to a file.
    pub body: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Text between `<tag>` and `</tag>`, every occurrence. Enough for the S3 answers used here.
pub fn xml_values(xml: &str, tag: &str) -> Vec<String> {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        let Some(j) = after.find(&close) else { break };
        out.push(
            after[..j]
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'"),
        );
        rest = &after[j + close.len()..];
    }
    out
}

pub struct S3 {
    cfg: S3Config,
    host: String,
    rt: tokio::runtime::Runtime,
}

impl S3 {
    pub fn new(cfg: S3Config) -> Result<S3, S3Error> {
        let host = cfg
            .endpoint
            .strip_prefix("http://")
            .ok_or_else(|| {
                S3Error::Config("only http:// endpoints are supported in this version".into())
            })?
            .trim_end_matches('/')
            .to_string();
        if host.is_empty() || cfg.bucket.is_empty() {
            return Err(S3Error::Config("endpoint and bucket are required".into()));
        }
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()?;
        Ok(S3 { cfg, host, rt })
    }

    pub fn config(&self) -> &S3Config {
        &self.cfg
    }

    /// One signed request. `to_file` receives the body of a successful answer.
    #[allow(clippy::too_many_arguments)]
    fn call(
        &self,
        method: &str,
        key: Option<&str>,
        query: &[(&str, &str)],
        extra: &[(&str, String)],
        body: Body,
        payload_sha256: String,
        to_file: Option<&Path>,
    ) -> Result<Response, S3Error> {
        let path = match key {
            Some(k) => format!("/{}/{}", self.cfg.bucket, k),
            None => format!("/{}", self.cfg.bucket),
        };
        let date = amz_now();
        let mut headers: Vec<(String, String)> = vec![
            ("host".into(), self.host.clone()),
            ("x-amz-content-sha256".into(), payload_sha256.clone()),
            ("x-amz-date".into(), date.clone()),
        ];
        for (k, v) in extra {
            headers.push((k.to_string(), v.clone()));
        }
        let auth = authorization(
            &self.cfg.access_key,
            &self.cfg.secret_key,
            &self.cfg.region,
            "s3",
            method,
            &path,
            query,
            &headers,
            &payload_sha256,
            &date,
        );
        let mut uri = uri_encode(&path, true);
        if !query.is_empty() {
            let q: Vec<String> = query
                .iter()
                .map(|(k, v)| {
                    if v.is_empty() {
                        uri_encode(k, false)
                    } else {
                        format!("{}={}", uri_encode(k, false), uri_encode(v, false))
                    }
                })
                .collect();
            uri = format!("{uri}?{}", q.join("&"));
        }
        let len = match &body {
            Body::Empty => 0,
            Body::Bytes(b) => b.len() as u64,
            Body::File(_, n) => *n,
        };
        let mut b = Request::builder().method(method).uri(uri);
        for (k, v) in &headers {
            b = b.header(k.as_str(), v.as_str());
        }
        b = b.header("authorization", auth);
        if len > 0 || method == "PUT" {
            b = b.header("content-length", len.to_string());
        }
        let req = b
            .body(Wire(Some(body)))
            .map_err(|e| S3Error::Config(e.to_string()))?;
        let host = self.host.clone();
        let to_file = to_file.map(Path::to_path_buf);
        let fut = async move {
            let tcp = tokio::time::timeout(
                std::time::Duration::from_secs(15),
                TcpStream::connect(&host),
            )
            .await
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::TimedOut, "connect timeout"))??;
            let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(tcp))
                .await
                .map_err(std::io::Error::other)?;
            tokio::spawn(async move {
                let _ = conn.await;
            });
            let resp = sender
                .send_request(req)
                .await
                .map_err(std::io::Error::other)?;
            let status = resp.status().as_u16();
            let headers: Vec<(String, String)> = resp
                .headers()
                .iter()
                .map(|(k, v)| (k.as_str().to_string(), v.to_str().unwrap_or("").to_string()))
                .collect();
            let mut incoming: Incoming = resp.into_body();
            let mut body = Vec::new();
            let mut file = match (&to_file, (200..300).contains(&status)) {
                (Some(p), true) => Some(std::fs::File::create(p)?),
                _ => None,
            };
            use hyper::body::Body as _;
            while let Some(frame) =
                std::future::poll_fn(|cx| std::pin::Pin::new(&mut incoming).poll_frame(cx)).await
            {
                let frame = frame.map_err(std::io::Error::other)?;
                if let Ok(data) = frame.into_data() {
                    match file.as_mut() {
                        Some(f) => f.write_all(&data)?,
                        None if body.len() < (4 << 20) => body.extend_from_slice(&data),
                        None => {}
                    }
                }
            }
            if let Some(f) = file.as_mut() {
                f.sync_all()?;
            }
            Ok::<_, std::io::Error>(Response {
                status,
                headers,
                body,
            })
        };
        let r = std::thread::scope(|s| {
            s.spawn(|| self.rt.block_on(fut))
                .join()
                .unwrap_or_else(|_| Err(std::io::Error::other("S3 request thread panicked")))
        })?;
        if !(200..300).contains(&r.status) {
            let text = String::from_utf8_lossy(&r.body);
            return Err(S3Error::Status {
                status: r.status,
                code: xml_values(&text, "Code")
                    .into_iter()
                    .next()
                    .unwrap_or_default(),
                message: xml_values(&text, "Message")
                    .into_iter()
                    .next()
                    .unwrap_or_default(),
            });
        }
        Ok(r)
    }

    fn empty_hash() -> String {
        hex(&Sha256::digest(b""))
    }

    /// Creates the bucket with Object Lock enabled (versioning comes with it).
    pub fn create_bucket_with_lock(&self) -> Result<(), S3Error> {
        self.call(
            "PUT",
            None,
            &[],
            &[("x-amz-bucket-object-lock-enabled", "true".into())],
            Body::Empty,
            S3::empty_hash(),
            None,
        )
        .map(|_| ())
    }

    /// Default retention for every new object version: COMPLIANCE for `days`.
    pub fn put_default_retention(&self, days: u32) -> Result<(), S3Error> {
        let xml = format!(
            "<ObjectLockConfiguration xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><ObjectLockEnabled>Enabled</ObjectLockEnabled><Rule><DefaultRetention><Mode>COMPLIANCE</Mode><Days>{days}</Days></DefaultRetention></Rule></ObjectLockConfiguration>"
        );
        let digest = Sha256::digest(xml.as_bytes());
        let h = hex(&digest);
        self.call(
            "PUT",
            None,
            &[("object-lock", "")],
            // Object Lock configuration needs an integrity header; SHA-256 avoids MD5.
            &[("x-amz-checksum-sha256", base64(&digest))],
            Body::Bytes(xml.into_bytes()),
            h,
            None,
        )
        .map(|_| ())
    }

    /// `Enabled`, `Suspended` or empty.
    pub fn versioning(&self) -> Result<String, S3Error> {
        let r = self.call(
            "GET",
            None,
            &[("versioning", "")],
            &[],
            Body::Empty,
            S3::empty_hash(),
            None,
        )?;
        Ok(xml_values(&String::from_utf8_lossy(&r.body), "Status")
            .into_iter()
            .next()
            .unwrap_or_default())
    }

    /// (lock enabled, default mode, default days) from the bucket's Object Lock configuration.
    pub fn lock_configuration(&self) -> Result<(bool, String, u32), S3Error> {
        let r = self.call(
            "GET",
            None,
            &[("object-lock", "")],
            &[],
            Body::Empty,
            S3::empty_hash(),
            None,
        )?;
        let x = String::from_utf8_lossy(&r.body).to_string();
        let enabled = xml_values(&x, "ObjectLockEnabled")
            .first()
            .map(String::as_str)
            == Some("Enabled");
        let mode = xml_values(&x, "Mode")
            .into_iter()
            .next()
            .unwrap_or_default();
        let days = xml_values(&x, "Days")
            .first()
            .and_then(|d| d.parse().ok())
            .or_else(|| {
                xml_values(&x, "Years")
                    .first()
                    .and_then(|y| y.parse::<u32>().ok())
                    .map(|y| y * 365)
            })
            .unwrap_or(0);
        Ok((enabled, mode, days))
    }

    /// Writes an object; returns its version id.
    pub fn put(&self, key: &str, body: Body, payload_sha256: String) -> Result<String, S3Error> {
        // A bucket with Object Lock needs an integrity header on every put; the server checks it.
        let raw: Vec<u8> = (0..payload_sha256.len())
            .step_by(2)
            .filter_map(|i| u8::from_str_radix(payload_sha256.get(i..i + 2)?, 16).ok())
            .collect();
        if raw.len() != 32 {
            return Err(S3Error::Config(
                "payload SHA-256 must be 64 hex digits".into(),
            ));
        }
        let check = [("x-amz-checksum-sha256", base64(&raw))];
        let r = self.call("PUT", Some(key), &[], &check, body, payload_sha256, None)?;
        Ok(r.header("x-amz-version-id").unwrap_or("").to_string())
    }

    pub fn put_bytes(&self, key: &str, bytes: Vec<u8>) -> Result<String, S3Error> {
        let h = hex(&Sha256::digest(&bytes));
        self.put(key, Body::Bytes(bytes), h)
    }

    /// Streams a file up; the caller passes its SHA-256 (computed while writing it).
    pub fn put_file(&self, key: &str, path: &Path, sha256: &str) -> Result<String, S3Error> {
        let f = std::fs::File::open(path)?;
        let n = f.metadata()?.len();
        self.put(key, Body::File(f, n), sha256.to_string())
    }

    pub fn get_bytes(&self, key: &str) -> Result<Vec<u8>, S3Error> {
        Ok(self
            .call(
                "GET",
                Some(key),
                &[],
                &[],
                Body::Empty,
                S3::empty_hash(),
                None,
            )?
            .body)
    }

    pub fn get_to_file(&self, key: &str, path: &Path) -> Result<(), S3Error> {
        self.call(
            "GET",
            Some(key),
            &[],
            &[],
            Body::Empty,
            S3::empty_hash(),
            Some(path),
        )
        .map(|_| ())
    }

    pub fn delete(&self, key: &str, version_id: Option<&str>) -> Result<(), S3Error> {
        let q: Vec<(&str, &str)> = version_id
            .map(|v| vec![("versionId", v)])
            .unwrap_or_default();
        self.call(
            "DELETE",
            Some(key),
            &q,
            &[],
            Body::Empty,
            S3::empty_hash(),
            None,
        )
        .map(|_| ())
    }

    /// Every key under `prefix` (ListObjectsV2, following continuation tokens).
    pub fn list(&self, prefix: &str) -> Result<Vec<String>, S3Error> {
        let mut out = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let mut q: Vec<(&str, &str)> = vec![("list-type", "2"), ("prefix", prefix)];
            if let Some(t) = &token {
                q.push(("continuation-token", t));
            }
            let r = self.call("GET", None, &q, &[], Body::Empty, S3::empty_hash(), None)?;
            let x = String::from_utf8_lossy(&r.body).to_string();
            out.extend(xml_values(&x, "Key"));
            if xml_values(&x, "IsTruncated").first().map(String::as_str) != Some("true") {
                return Ok(out);
            }
            token = xml_values(&x, "NextContinuationToken").into_iter().next();
            if token.is_none() {
                return Ok(out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWS SigV4 test suite, "get-vanilla".
    #[test]
    fn sigv4_get_vanilla() {
        let h = vec![
            ("host".to_string(), "example.amazonaws.com".to_string()),
            ("x-amz-date".to_string(), "20150830T123600Z".to_string()),
        ];
        let a = authorization(
            "AKIDEXAMPLE",
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
            "us-east-1",
            "service",
            "GET",
            "/",
            &[],
            &h,
            &hex(&Sha256::digest(b"")),
            "20150830T123600Z",
        );
        assert_eq!(
            a,
            "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, SignedHeaders=host;x-amz-date, Signature=5fa00fa31553b73ebf1942676e86291e8372ff2a2260956d9b8aae1d763fbf31"
        );
    }

    /// The S3 documentation example "GET Object" (examplebucket, test.txt, Range bytes=0-9).
    #[test]
    fn sigv4_s3_get_object_example() {
        let empty = hex(&Sha256::digest(b""));
        let h = vec![
            (
                "host".to_string(),
                "examplebucket.s3.amazonaws.com".to_string(),
            ),
            ("range".to_string(), "bytes=0-9".to_string()),
            ("x-amz-content-sha256".to_string(), empty.clone()),
            ("x-amz-date".to_string(), "20130524T000000Z".to_string()),
        ];
        let a = authorization(
            "AKIAIOSFODNN7EXAMPLE",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "us-east-1",
            "s3",
            "GET",
            "/test.txt",
            &[],
            &h,
            &empty,
            "20130524T000000Z",
        );
        assert!(
            a.ends_with(
                "Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
            ),
            "{a}"
        );
    }

    #[test]
    fn dates_and_xml() {
        assert_eq!(amz_date(0), "19700101T000000Z");
        assert_eq!(amz_date(1_369_353_600), "20130524T000000Z");
        assert_eq!(
            xml_values("<a><Key>x/1</Key><Key>y&amp;z</Key></a>", "Key"),
            ["x/1", "y&z"]
        );
        assert_eq!(uri_encode("runs/a b", false), "runs%2Fa%20b");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64(b"f"), "Zg==");
    }
}
