//! Fuzz target: a whole file, read through the seekable path the sandbox worker uses. The same
//! output contract as `parse_moov` applies.
#![no_main]

use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|data: &[u8]| {
    if let Ok(info) = pme_mp4::read_from(&mut Cursor::new(data)) {
        assert_ne!(
            info.duration_ms,
            Some(0),
            "zero duration must be reported as unknown"
        );
        assert_ne!(
            info.creation_unix,
            Some(0),
            "creation time 0 must be reported as unknown"
        );
        assert_eq!(
            info.width == 0,
            info.height == 0,
            "width and height are set together"
        );
    }
});
