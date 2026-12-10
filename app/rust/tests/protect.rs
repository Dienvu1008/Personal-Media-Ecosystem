//! "Protect my library" through the app calls, against a real Hub and a real S3 target with
//! Object Lock (increment 02.3). Needs `PME_S3_ENDPOINT` (see core/pme_hub/tests/common/s3env.rs);
//! without it the test says so and returns, unless `PME_REQUIRE_S3=1`.

use pme_hub::{Hub, HubOptions, Running, SystemClock};
use rust_lib_pme_app::{hub as app_hub, protect, session};
use std::sync::Arc;

fn jpeg(seed: u8) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend((0..3000).map(|i: u32| (i as u8).wrapping_mul(13).wrapping_add(seed)));
    v
}

#[test]
fn protect_my_library_then_items_become_protected() {
    let Ok(endpoint) = std::env::var("PME_S3_ENDPOINT") else {
        assert_ne!(
            std::env::var("PME_REQUIRE_S3").as_deref(),
            Ok("1"),
            "PME_S3_ENDPOINT is not set but PME_REQUIRE_S3=1"
        );
        eprintln!("skipped, PME_S3_ENDPOINT is not set");
        return;
    };
    let root = std::env::temp_dir().join(format!("pme-app-protect-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("photos")).unwrap();
    // SAFETY of set_var: this test binary has one test, so no other thread reads the variable.
    unsafe { std::env::set_var("PME_DEVICE_DIR", root.join("device")) };
    std::fs::write(root.join("photos").join("a.jpg"), jpeg(1)).unwrap();

    let opts = HubOptions {
        worker: Some(root.join("no-worker")),
        ..HubOptions::default()
    };
    let hub = Hub::open(&root.join("hub"), Arc::new(SystemClock), opts).unwrap();
    let running = Running::start(hub.clone(), "127.0.0.1:0".parse().unwrap()).unwrap();
    let code = hub.start_pairing("local-admin:test").unwrap();
    app_hub::begin_pairing(&running.address.to_string(), &code.code, "Test PC").unwrap();
    hub.confirm(&hub.pending().unwrap()[0].device_id, "local-admin:test")
        .unwrap();
    assert_eq!(app_hub::poll_pairing().unwrap().state, "paired");

    // No target: the screen says what to do at the Hub, and sending is refused.
    let st = protect::status().unwrap();
    assert_eq!(st.state, "no-target");
    assert!(st.message.unwrap().contains("pme_hub backup configure"));
    let lib = root.join("library");
    session::open_library(
        lib.to_str().unwrap(),
        Some(root.join("no-worker").to_str().unwrap()),
    )
    .unwrap();
    session::import_folder(root.join("photos").to_str().unwrap(), Box::new(|_| {})).unwrap();
    let r = session::sync_to_hub(Box::new(|_| {})).unwrap();
    assert_eq!((r.committed, r.failed), (0, 1), "{r:?}");
    assert_eq!(r.failures[0].reason, "no-protection-path");

    let bucket = format!("pme-app-{}", std::process::id());
    let check = hub
        .backup_configure(
            &endpoint,
            "us-east-1",
            &bucket,
            &std::env::var("PME_S3_ACCESS_KEY").unwrap_or_else(|_| "pmeadmin".into()),
            &std::env::var("PME_S3_SECRET_KEY").unwrap_or_else(|_| "pmeadmin-secret-123".into()),
            true,
            "local-admin:test",
        )
        .unwrap();
    assert!(check.qualified, "{check:?}");
    assert_eq!(protect::status().unwrap().state, "ready");

    // The disclosure keeps its three facts; the code is shown only after it is accepted.
    let d = protect::DISCLOSURE;
    assert!(d.contains("backup copies") && d.contains("neither can anyone else"));
    assert!(d.contains("normal form on your own devices") && d.contains("not affected"));
    assert!(protect::confirm("anything").is_err(), "nothing is waiting");
    assert!(protect::start(false).is_err());
    let shown = protect::start(true).unwrap();
    assert_eq!(shown.len(), 58 + 14, "58 characters in groups of 4");
    // A typo and a different code are refused; the flow stays open.
    let mut typo = shown.clone().into_bytes();
    typo[0] = if typo[0] == b'a' { b'b' } else { b'a' };
    let e = protect::confirm(&String::from_utf8(typo).unwrap()).unwrap_err();
    assert!(e.contains("mistyped"), "{e}");
    assert_eq!(protect::status().unwrap().state, "ready");
    let st = protect::confirm(&shown.to_uppercase().replace('-', " ")).unwrap();
    assert_eq!(st.state, "enabled");
    assert_eq!(protect::status().unwrap().key_id, st.key_id);
    assert!(protect::confirm(&shown).is_err(), "the code is forgotten");
    let record =
        std::fs::read_to_string(root.join("device").join("protection-confirmed.json")).unwrap();
    assert!(record.contains(protect::DISCLOSURE_VERSION));
    assert!(!record.contains(&shown) && !record.contains(&shown.replace('-', "")));

    // Send, back up at the Hub, send again: the item is Protected.
    let r = session::sync_to_hub(Box::new(|_| {})).unwrap();
    assert_eq!((r.committed, r.receipts), (1, 0), "{r:?}");
    let run = hub.backup_run().unwrap();
    assert_eq!(run.receipts_issued, 1, "{run:?}");
    let r = session::sync_to_hub(Box::new(|_| {})).unwrap();
    assert_eq!(r.receipts, 1, "{r:?}");
    let item = &session::timeline(None, 10).unwrap().items[0];
    let s = session::asset_hub_state(&item.asset_id).unwrap();
    assert_eq!((s.at_hub, s.protected), (1, 1));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let at = s.protected_at.expect("the receipt time");
    assert!((now - 600..=now).contains(&at), "{at} vs {now}");

    session::close_library();
    drop(running);
    drop(hub);
    let _ = std::fs::remove_dir_all(&root);
}
