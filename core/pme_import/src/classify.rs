//! File type classification (decision H2). The extension decides what a file is. The leading bytes
//! only decide whether metadata extraction is attempted: a media file whose bytes do not match its
//! extension is still preserved as an Original.

use pme_catalog::Role;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Photo,
    Video,
    Sidecar,
    NotMedia,
}

/// Which metadata reader applies. Only the MP4 family has one in Phase 01 (decision H8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    Mp4Family,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub kind: Kind,
    pub role: Role,
    pub extension: String,
    pub reader: Reader,
}

const JPEG: &[&str] = &["jpg", "jpeg"];
const RAW: &[&str] = &[
    "dng", "cr2", "cr3", "nef", "arw", "orf", "rw2", "raf", "srw", "pef",
];
const PHOTO: &[&str] = &["png", "gif", "bmp", "webp", "heic", "heif", "tif", "tiff"];
const VIDEO: &[&str] = &[
    "mp4", "mov", "m4v", "3gp", "mkv", "avi", "webm", "mpg", "mpeg", "vob", "flv", "wmv",
];
const SIDECAR: &[&str] = &["xmp", "aae"];
const MP4_FAMILY: &[&str] = &["mp4", "mov", "m4v", "3gp"];

pub fn classify(path: &Path) -> Classification {
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let has = |list: &[&str]| list.contains(&extension.as_str());
    let (kind, role) = if has(JPEG) {
        (Kind::Photo, Role::Jpeg)
    } else if has(RAW) {
        (Kind::Photo, Role::Raw)
    } else if has(PHOTO) {
        (Kind::Photo, Role::Still)
    } else if has(VIDEO) {
        (Kind::Video, Role::Video)
    } else if has(SIDECAR) {
        (Kind::Sidecar, Role::Sidecar)
    } else {
        // The role of a skipped file is never stored.
        (Kind::NotMedia, Role::Still)
    };
    let reader = if has(MP4_FAMILY) {
        Reader::Mp4Family
    } else {
        Reader::None
    };
    Classification {
        kind,
        role,
        extension,
        reader,
    }
}

/// Does the start of the file look like what the extension claims? `None` means no check exists
/// for this extension (it is then treated as matching, because nothing can be said against it).
pub fn signature_matches(extension: &str, head: &[u8]) -> Option<bool> {
    let at = |off: usize, bytes: &[u8]| {
        head.len() >= off + bytes.len() && &head[off..off + bytes.len()] == bytes
    };
    let ftyp = at(4, b"ftyp");
    Some(match extension {
        "jpg" | "jpeg" => at(0, &[0xFF, 0xD8, 0xFF]),
        "png" => at(0, &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]),
        "gif" => at(0, b"GIF87a") || at(0, b"GIF89a"),
        "bmp" => at(0, b"BM"),
        "webp" => at(0, b"RIFF") && at(8, b"WEBP"),
        "heic" | "heif" => ftyp,
        "tif" | "tiff" | "dng" | "cr2" | "nef" | "arw" => at(0, b"II*\0") || at(0, b"MM\0*"),
        "cr3" => ftyp,
        "mp4" | "m4v" | "3gp" => {
            ftyp || [
                "moov", "mdat", "wide", "free", "skip", "pnot", "junk", "moof", "styp", "sidx",
            ]
            .iter()
            .any(|t| at(4, t.as_bytes()))
        }
        // QuickTime files may begin with any of these atoms and often have no `ftyp`.
        "mov" => {
            ftyp || [
                "moov", "mdat", "wide", "free", "skip", "pnot", "junk", "moof", "styp", "sidx",
            ]
            .iter()
            .any(|t| at(4, t.as_bytes()))
        }
        "mkv" | "webm" => at(0, &[0x1A, 0x45, 0xDF, 0xA3]),
        "avi" => at(0, b"RIFF") && at(8, b"AVI "),
        "flv" => at(0, b"FLV"),
        "mpg" | "mpeg" | "vob" => at(0, &[0x00, 0x00, 0x01]),
        "wmv" => at(0, &[0x30, 0x26, 0xB2, 0x75]),
        "xmp" | "aae" => return None,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_map_to_kinds_and_roles_case_insensitively() {
        let c = |p: &str| classify(Path::new(p));
        assert_eq!(
            (c("a/IMG_1.JPG").kind, c("a/IMG_1.JPG").role),
            (Kind::Photo, Role::Jpeg)
        );
        assert_eq!(c("x.jpeg").role, Role::Jpeg);
        assert_eq!(c("x.CR2").role, Role::Raw);
        assert_eq!(c("x.png").role, Role::Still);
        assert_eq!(
            (c("v.MOV").kind, c("v.MOV").role),
            (Kind::Video, Role::Video)
        );
        assert_eq!(c("v.mkv").reader, Reader::None);
        assert_eq!(c("v.mp4").reader, Reader::Mp4Family);
        assert_eq!(c("v.3gp").reader, Reader::Mp4Family);
        assert_eq!(
            (c("x.XMP").kind, c("x.XMP").role),
            (Kind::Sidecar, Role::Sidecar)
        );
        for no in [
            "notes.txt",
            "Makefile",
            "a.exe",
            "archive.zip",
            "x.THM",
            "dot.",
            ".jpg-not",
        ] {
            assert_eq!(c(no).kind, Kind::NotMedia, "{no}");
        }
    }

    #[test]
    fn signatures_are_checked_where_a_check_exists() {
        assert_eq!(
            signature_matches("jpg", &[0xFF, 0xD8, 0xFF, 0xE0]),
            Some(true)
        );
        assert_eq!(signature_matches("jpg", b"hello world"), Some(false));
        assert_eq!(signature_matches("jpg", b""), Some(false));
        assert_eq!(signature_matches("mp4", b"\0\0\0\x18ftypisom"), Some(true));
        assert_eq!(
            signature_matches("mov", b"\0\0\0\x14pnot\0\0\0\0"),
            Some(true)
        );
        assert_eq!(
            signature_matches("mp4", b"MZ\x90\0this is an exe"),
            Some(false)
        );
        // Fragment-only segments are MP4 even without ftyp or moov (seen in real files).
        assert_eq!(
            signature_matches("mp4", b"\0\0\0\x18moof\0\0\0\0"),
            Some(true)
        );
        assert_eq!(
            signature_matches("mp4", b"\0\0\0\x18styp\0\0\0\0"),
            Some(true)
        );
        assert_eq!(
            signature_matches("webp", b"RIFF\x10\0\0\0WEBPVP8 "),
            Some(true)
        );
        assert_eq!(
            signature_matches("avi", b"RIFF\x10\0\0\0AVI LIST"),
            Some(true)
        );
        assert_eq!(signature_matches("xmp", b"<x:xmpmeta"), None);
        assert_eq!(signature_matches("rw2", b"anything"), None);
    }
}
