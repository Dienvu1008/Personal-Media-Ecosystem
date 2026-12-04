//! Fuzz target: the body of a `moov` box. Besides "no panic, no hang", it checks the reader's
//! output contract: a duration of 0 is never reported (it is `None`), and a creation time is never
//! before 1970 or 0.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(info) = pme_mp4::parse_moov(data) {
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
        // Width and height come from one tkhd and are set together.
        assert_eq!(
            info.width == 0,
            info.height == 0,
            "width and height are set together"
        );
    }
});
