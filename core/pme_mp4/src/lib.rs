//! B1: a minimal, bounded, pure-Rust MP4/MOV header reader (Reviewer-approved for Phase 01). It reads only `moov`,
//! `mvhd` (duration, timescale, creation time) and `tkhd` (width, height). It decodes no media.
//! Spike code, not product code. Every size is checked against the remaining bytes; recursion
//! depth, box count and `moov` size are capped, so malformed input returns `Err`, never loops.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const MAX_MOOV_BYTES: u64 = 16 * 1024 * 1024;
const MAX_BOXES: usize = 10_000;
const MAX_DEPTH: u32 = 6;
const MAC_TO_UNIX_SECONDS: u64 = 2_082_844_800;

#[derive(Debug, PartialEq, Clone, Default)]
pub struct Mp4Info {
    /// `None` = unknown. A stored duration of 0 (fragmented files keep the real length in
    /// `mehd`/`sidx`, which this reader does not read) or the all-ones "unknown" value is `None`.
    pub duration_ms: Option<u64>,
    /// Unix seconds, or `None` when the container stores 0 or a pre-1970 value.
    pub creation_unix: Option<u64>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, PartialEq)]
pub enum Mp4Error {
    Io,
    NoMoov,
    NoMvhd,
    Malformed(&'static str),
    TooLarge,
}

fn be32(b: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        b.get(p..p.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn be64(b: &[u8], p: usize) -> Option<u64> {
    Some(u64::from_be_bytes(
        b.get(p..p.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// Header of the box at `pos`: (type, header length, total length). Total length is clamped to the
/// slice only when the file says "extends to end" (size 0); otherwise an overrun is an error.
fn header(b: &[u8], pos: usize) -> Result<([u8; 4], usize, usize), Mp4Error> {
    let size = be32(b, pos).ok_or(Mp4Error::Malformed("short header"))? as u64;
    let typ: [u8; 4] = b
        .get(pos + 4..pos + 8)
        .ok_or(Mp4Error::Malformed("short header"))?
        .try_into()
        .unwrap();
    let (hdr, total) = match size {
        0 => (8usize, (b.len() - pos) as u64),
        1 => (
            16usize,
            be64(b, pos + 8).ok_or(Mp4Error::Malformed("short header"))?,
        ),
        n => (8usize, n),
    };
    if total < hdr as u64 {
        return Err(Mp4Error::Malformed("box smaller than header"));
    }
    if total > (b.len() - pos) as u64 {
        return Err(Mp4Error::Malformed("box exceeds container"));
    }
    Ok((typ, hdr, total as usize))
}

fn parse_mvhd(p: &[u8], out: &mut Mp4Info) -> Result<(), Mp4Error> {
    let v = *p.first().ok_or(Mp4Error::Malformed("mvhd empty"))?;
    let bad = Mp4Error::Malformed("mvhd short");
    let (creation, timescale, duration) = match v {
        0 => (
            be32(p, 4).ok_or(Mp4Error::Malformed("mvhd short"))? as u64,
            be32(p, 12).ok_or(Mp4Error::Malformed("mvhd short"))?,
            be32(p, 16).ok_or(Mp4Error::Malformed("mvhd short"))? as u64,
        ),
        1 => (
            be64(p, 4).ok_or(Mp4Error::Malformed("mvhd short"))?,
            be32(p, 20).ok_or(Mp4Error::Malformed("mvhd short"))?,
            be64(p, 24).ok_or(bad)?,
        ),
        _ => return Err(Mp4Error::Malformed("mvhd version")),
    };
    if timescale == 0 {
        return Err(Mp4Error::Malformed("timescale 0"));
    }
    let unknown = duration == 0 || (v == 0 && duration == u32::MAX as u64) || duration == u64::MAX;
    out.duration_ms = if unknown {
        None
    } else {
        // Rounded up, so a non-zero stored duration is never reported as 0 ms (found by fuzzing:
        // 1 tick at a timescale above 1000 used to round down to 0).
        let ms = (duration as u128 * 1000).div_ceil(timescale as u128);
        Some(ms.min(u64::MAX as u128) as u64)
    };
    out.creation_unix = creation.checked_sub(MAC_TO_UNIX_SECONDS).filter(|&s| s > 0);
    Ok(())
}

fn parse_tkhd(p: &[u8], out: &mut Mp4Info) -> Result<(), Mp4Error> {
    let v = *p.first().ok_or(Mp4Error::Malformed("tkhd empty"))?;
    let off = match v {
        0 => 76,
        1 => 88,
        _ => return Err(Mp4Error::Malformed("tkhd version")),
    };
    let w = be32(p, off).ok_or(Mp4Error::Malformed("tkhd short"))? >> 16;
    let h = be32(p, off + 4).ok_or(Mp4Error::Malformed("tkhd short"))? >> 16;
    if out.width == 0 && w > 0 && h > 0 {
        out.width = w;
        out.height = h;
    }
    Ok(())
}

fn walk(
    b: &[u8],
    depth: u32,
    count: &mut usize,
    out: &mut Mp4Info,
    seen_mvhd: &mut bool,
) -> Result<(), Mp4Error> {
    if depth > MAX_DEPTH {
        return Err(Mp4Error::Malformed("nesting too deep"));
    }
    let mut pos = 0usize;
    while pos < b.len() {
        *count += 1;
        if *count > MAX_BOXES {
            return Err(Mp4Error::Malformed("too many boxes"));
        }
        let (typ, hdr, total) = header(b, pos)?;
        let body = &b[pos + hdr..pos + total];
        match &typ {
            b"mvhd" => {
                parse_mvhd(body, out)?;
                *seen_mvhd = true;
            }
            b"tkhd" => parse_tkhd(body, out)?,
            b"trak" => walk(body, depth + 1, count, out, seen_mvhd)?,
            _ => {}
        }
        pos += total; // total >= hdr >= 8, so this always advances
    }
    Ok(())
}

/// Parse the body of a `moov` box (the bytes after its header).
pub fn parse_moov(body: &[u8]) -> Result<Mp4Info, Mp4Error> {
    let mut out = Mp4Info::default();
    let (mut count, mut seen) = (0usize, false);
    walk(body, 0, &mut count, &mut out, &mut seen)?;
    if !seen {
        return Err(Mp4Error::NoMvhd);
    }
    Ok(out)
}

/// Opens `path` read-only and reads it with `read_from`.
pub fn read_file(path: &Path) -> Result<Mp4Info, Mp4Error> {
    let mut f = File::open(path).map_err(|_| Mp4Error::Io)?;
    read_from(&mut f)
}

/// Walk top-level boxes with seeks, read only `moov` (capped), never `mdat`. Works on any
/// readable, seekable source, for example a handle inherited from a parent process.
pub fn read_from<R: Read + Seek>(f: &mut R) -> Result<Mp4Info, Mp4Error> {
    let len = f.seek(SeekFrom::End(0)).map_err(|_| Mp4Error::Io)?;
    let mut pos = 0u64;
    for _ in 0..MAX_BOXES {
        if pos + 8 > len {
            return Err(Mp4Error::NoMoov);
        }
        f.seek(SeekFrom::Start(pos)).map_err(|_| Mp4Error::Io)?;
        let mut h = [0u8; 16];
        let n = f.read(&mut h).map_err(|_| Mp4Error::Io)?;
        if n < 8 {
            return Err(Mp4Error::Malformed("short header"));
        }
        let size32 = u32::from_be_bytes(h[0..4].try_into().unwrap()) as u64;
        let typ: [u8; 4] = h[4..8].try_into().unwrap();
        let (hdr, total) = match size32 {
            1 if n >= 16 => (16u64, u64::from_be_bytes(h[8..16].try_into().unwrap())),
            1 => return Err(Mp4Error::Malformed("short header")),
            0 => (8u64, len - pos),
            s => (8u64, s),
        };
        if total < hdr {
            return Err(Mp4Error::Malformed("box smaller than header"));
        }
        if total > len - pos {
            return Err(Mp4Error::Malformed("box exceeds file"));
        }
        if &typ == b"moov" {
            let body_len = total - hdr;
            if body_len > MAX_MOOV_BYTES {
                return Err(Mp4Error::TooLarge);
            }
            f.seek(SeekFrom::Start(pos + hdr))
                .map_err(|_| Mp4Error::Io)?;
            let mut body = vec![0u8; body_len as usize];
            f.read_exact(&mut body).map_err(|_| Mp4Error::Io)?;
            return parse_moov(&body);
        }
        pos += total;
    }
    Err(Mp4Error::Malformed("too many top-level boxes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bx(typ: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(typ);
        v.extend_from_slice(body);
        v
    }
    fn mvhd_v0(creation: u32, timescale: u32, duration: u32) -> Vec<u8> {
        let mut b = vec![0u8; 100];
        b[4..8].copy_from_slice(&creation.to_be_bytes());
        b[12..16].copy_from_slice(&timescale.to_be_bytes());
        b[16..20].copy_from_slice(&duration.to_be_bytes());
        bx(b"mvhd", &b)
    }
    fn mvhd_v1(creation: u64, timescale: u32, duration: u64) -> Vec<u8> {
        let mut b = vec![0u8; 112];
        b[0] = 1;
        b[4..12].copy_from_slice(&creation.to_be_bytes());
        b[20..24].copy_from_slice(&timescale.to_be_bytes());
        b[24..32].copy_from_slice(&duration.to_be_bytes());
        bx(b"mvhd", &b)
    }
    fn tkhd_v0(w: u32, h: u32) -> Vec<u8> {
        let mut b = vec![0u8; 84];
        b[76..80].copy_from_slice(&(w << 16).to_be_bytes());
        b[80..84].copy_from_slice(&(h << 16).to_be_bytes());
        bx(b"tkhd", &b)
    }
    pub fn sample() -> Vec<u8> {
        // 2021-01-01T00:00:00Z = 1609459200 unix
        let creation = (1_609_459_200u64 + MAC_TO_UNIX_SECONDS) as u32;
        let moov = bx(
            b"moov",
            &[
                mvhd_v0(creation, 600, 3000),
                bx(b"trak", &tkhd_v0(1920, 1080)),
            ]
            .concat(),
        );
        [
            bx(b"ftyp", b"isom\0\0\0\0isom"),
            bx(b"mdat", &[0u8; 64]),
            moov,
        ]
        .concat()
    }

    #[test]
    fn valid_v0_after_mdat() {
        let f = sample();
        let moov_at = f.len() - (8 + 108 + 8 + 8 + 84);
        let info = parse_moov(&f[moov_at + 8..]).unwrap();
        assert_eq!(
            info,
            Mp4Info {
                duration_ms: Some(5000),
                creation_unix: Some(1_609_459_200),
                width: 1920,
                height: 1080
            }
        );
    }

    #[test]
    fn valid_v1_64bit() {
        let moov = [mvhd_v1(0, 1000, 12_345), bx(b"trak", &tkhd_v0(640, 480))].concat();
        let info = parse_moov(&moov).unwrap();
        assert_eq!(info.duration_ms, Some(12_345));
        assert_eq!(info.creation_unix, None, "creation 0 is unknown, not 1904");
        assert_eq!((info.width, info.height), (640, 480));
    }

    #[test]
    fn zero_or_all_ones_duration_is_unknown_not_zero() {
        let t = |m: Vec<u8>| parse_moov(&m).unwrap().duration_ms;
        assert_eq!(
            t(mvhd_v0(0, 1000, 0)),
            None,
            "fragmented file: mvhd duration 0"
        );
        assert_eq!(t(mvhd_v0(0, 1000, u32::MAX)), None);
        assert_eq!(t(mvhd_v1(0, 1000, 0)), None);
        assert_eq!(t(mvhd_v1(0, 1000, u64::MAX)), None);
        assert_eq!(
            t(mvhd_v0(0, 1000, 1)),
            Some(1),
            "a real 1 ms duration stays known"
        );
        assert_eq!(
            t(mvhd_v0(0, 90_000, 1)),
            Some(1),
            "under 1 ms rounds up, never to 0"
        );
        assert_eq!(t(mvhd_v0(0, 600, 3001)), Some(5002), "rounded up, not down");
        assert!(t(mvhd_v1(0, u32::MAX, u64::MAX - 1)).is_some_and(|d| d > 0));
    }

    #[test]
    fn read_file_skips_mdat_and_finds_moov() {
        let dir = std::env::temp_dir().join(format!("pme-b1-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.mp4");
        std::fs::write(&p, sample()).unwrap();
        assert_eq!(read_file(&p).unwrap().duration_ms, Some(5000));
        std::fs::write(&p, b"not an mp4 at all, just text").unwrap();
        assert!(read_file(&p).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn malformed_inputs_return_errors() {
        assert!(parse_moov(&[]).is_err()); // no mvhd
        assert!(parse_moov(&[0, 0, 0, 4, b'm', b'v', b'h', b'd']).is_err()); // size < header
        assert!(parse_moov(&[0, 0, 0, 0xFF, b'm', b'v', b'h', b'd']).is_err()); // overruns
        let zero_ts = bx(b"mvhd", &[0u8; 100]);
        assert_eq!(
            parse_moov(&zero_ts),
            Err(Mp4Error::Malformed("timescale 0"))
        );
        // Nesting bomb: trak inside trak inside trak ...
        let mut b = tkhd_v0(1, 1);
        for _ in 0..50 {
            b = bx(b"trak", &b);
        }
        assert!(parse_moov(&b).is_err());
        // Box-count bomb: many tiny boxes.
        let tiny = bx(b"free", &[]).repeat(20_000);
        assert_eq!(
            parse_moov(&tiny),
            Err(Mp4Error::Malformed("too many boxes"))
        );
    }

    #[test]
    fn fuzz_smoke_never_panics_or_hangs() {
        // Deterministic xorshift mutation of a valid sample. A smoke test, NOT a fuzzing campaign.
        let base = sample();
        let moov_at = base.len() - (8 + 108 + 8 + 8 + 84);
        let moov = base[moov_at + 8..].to_vec();
        let mut s = 0x9E3779B97F4A7C15u64;
        let mut next = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let start = std::time::Instant::now();
        let (mut ok, mut err) = (0u32, 0u32);
        for _ in 0..300_000 {
            let mut m = moov.clone();
            for _ in 0..(1 + next() % 6) {
                let i = (next() as usize) % m.len();
                match next() % 4 {
                    0 => m[i] ^= 1 << (next() % 8),
                    1 => m[i] = next() as u8,
                    2 => m.truncate(i.max(1)),
                    _ => m.insert(i, next() as u8),
                }
                if m.is_empty() {
                    m.push(0);
                }
            }
            match parse_moov(&m) {
                Ok(_) => ok += 1,
                Err(_) => err += 1,
            }
        }
        println!(
            "B1 fuzz smoke: 300000 mutants, {ok} parsed, {err} rejected, {:?}",
            start.elapsed()
        );
        assert!(start.elapsed().as_secs() < 20);
        assert!(err > 0 && ok > 0);
    }
}

#[cfg(test)]
mod read_from_tests {
    use super::*;
    use std::io::Cursor;

    fn box_of(typ: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(typ);
        v.extend_from_slice(body);
        v
    }

    #[test]
    fn reads_from_any_seekable_source_and_never_loads_mdat() {
        let mut mvhd = vec![0u8; 100];
        mvhd[12..16].copy_from_slice(&1000u32.to_be_bytes());
        mvhd[16..20].copy_from_slice(&2500u32.to_be_bytes());
        let moov = box_of(b"moov", &box_of(b"mvhd", &mvhd));
        let file = [
            box_of(b"ftyp", b"isom\0\0\0\0"),
            box_of(b"mdat", &vec![7u8; 300_000]),
            moov,
        ]
        .concat();
        let info = read_from(&mut Cursor::new(file)).unwrap();
        assert_eq!(info.duration_ms, Some(2500));
        assert_eq!(
            read_from(&mut Cursor::new(Vec::new())),
            Err(Mp4Error::NoMoov)
        );
        assert!(read_from(&mut Cursor::new(b"not a video at all".to_vec())).is_err());
    }
}
