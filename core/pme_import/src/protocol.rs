//! The one-line text protocol between the sandbox worker and the importer. The importer treats the
//! worker's output as untrusted: it accepts exactly this shape and nothing else.
//!
//! `PMEMETA1 duration_ms=<n|-> width=<n|-> height=<n|-> creation_unix=<n|->` followed by an
//! optional newline. `-` means unknown.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkerMeta {
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub creation_unix: Option<u64>,
}

pub fn format_line(m: &WorkerMeta) -> String {
    fn f<T: ToString>(v: &Option<T>) -> String {
        v.as_ref().map_or("-".to_string(), |x| x.to_string())
    }
    format!(
        "PMEMETA1 duration_ms={} width={} height={} creation_unix={}\n",
        f(&m.duration_ms),
        f(&m.width),
        f(&m.height),
        f(&m.creation_unix)
    )
}

/// Maximum accepted output size.
pub const MAX_LINE: usize = 256;

fn value<T: std::str::FromStr>(part: &str, key: &str) -> Result<Option<T>, String> {
    let v = part
        .strip_prefix(key)
        .and_then(|r| r.strip_prefix('='))
        .ok_or_else(|| format!("expected field {key}"))?;
    if v == "-" {
        return Ok(None);
    }
    // Digits only: no sign, no spaces, no leading plus, at most 20 characters.
    if v.is_empty() || v.len() > 20 || !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("bad value for {key}"));
    }
    v.parse::<T>()
        .map(Some)
        .map_err(|_| format!("bad value for {key}"))
}

pub fn parse_line(bytes: &[u8]) -> Result<WorkerMeta, String> {
    if bytes.len() > MAX_LINE {
        return Err("output too long".into());
    }
    let s = std::str::from_utf8(bytes).map_err(|_| "output is not UTF-8")?;
    let s = s.strip_suffix('\n').unwrap_or(s);
    let parts: Vec<&str> = s.split(' ').collect();
    if parts.len() != 5 || parts[0] != "PMEMETA1" {
        return Err("unexpected output shape".into());
    }
    let m = WorkerMeta {
        duration_ms: value(parts[1], "duration_ms")?,
        width: value(parts[2], "width")?,
        height: value(parts[3], "height")?,
        creation_unix: value(parts[4], "creation_unix")?,
    };
    // A zero size is not a size. The catalog also refuses it.
    if m.width == Some(0) || m.height == Some(0) {
        return Err("zero dimension".into());
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_unknowns() {
        let m = WorkerMeta {
            duration_ms: Some(5000),
            width: Some(1920),
            height: Some(1080),
            creation_unix: Some(1_609_459_200),
        };
        assert_eq!(parse_line(format_line(&m).as_bytes()).unwrap(), m);
        let none = WorkerMeta::default();
        assert_eq!(parse_line(format_line(&none).as_bytes()).unwrap(), none);
        assert!(parse_line(b"PMEMETA1 duration_ms=1 width=- height=- creation_unix=-").is_ok());
    }

    #[test]
    fn anything_else_is_rejected() {
        for bad in [
            &b""[..],
            b"hello",
            b"PMEMETA2 duration_ms=1 width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=1 width=1 height=1",
            b"PMEMETA1 duration_ms=1 width=1 height=1 creation_unix=1 extra=2",
            b"PMEMETA1 width=1 duration_ms=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=-1 width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=+1 width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=1.5 width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms= width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=99999999999999999999999 width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=1 width=99999999999 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=1 width=0 height=1 creation_unix=1",
            b"PMEMETA1  duration_ms=1 width=1 height=1 creation_unix=1",
            b"PMEMETA1 duration_ms=1 width=1 height=1 creation_unix=1\n\n",
            b"\xff\xfe",
        ] {
            assert!(
                parse_line(bad).is_err(),
                "{:?}",
                String::from_utf8_lossy(bad)
            );
        }
        assert!(parse_line(&vec![b'x'; 300]).is_err());
    }
}
