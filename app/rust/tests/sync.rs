//! The app's send-to-Hub calls against a real Hub on the loopback interface (increment 02.2).

use pme_hub::{Hub, HubOptions, Running, SystemClock};
use rust_lib_pme_app::{hub as app_hub, session};
use std::sync::{Arc, Mutex};

fn jpeg(seed: u8) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend((0..3000).map(|i: u32| (i as u8).wrapping_mul(13).wrapping_add(seed)));
    v
}

#[test]
fn send_a_library_to_the_hub_through_the_app_calls() {
    let root = std::env::temp_dir().join(format!("pme-app-sync-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("photos")).unwrap();
    // SAFETY of set_var: this test binary has one test, so no other thread reads the variable.
    unsafe { std::env::set_var("PME_DEVICE_DIR", root.join("device")) };
    for (i, name) in ["a.jpg", "b.jpg", "c.jpg"].iter().enumerate() {
        std::fs::write(root.join("photos").join(name), jpeg(i as u8)).unwrap();
    }

    let opts = HubOptions {
        worker: Some(root.join("no-worker")),
        require_interim_backup: false,
        ..HubOptions::default()
    };
    let hub = Hub::open(&root.join("hub"), Arc::new(SystemClock), opts).unwrap();
    let running = Running::start(hub.clone(), "127.0.0.1:0".parse().unwrap()).unwrap();
    let code = hub.start_pairing("local-admin:test").unwrap();
    app_hub::begin_pairing(&running.address.to_string(), &code.code, "Test PC").unwrap();
    hub.confirm(&hub.pending().unwrap()[0].device_id, "local-admin:test")
        .unwrap();
    assert_eq!(app_hub::poll_pairing().unwrap().state, "paired");

    let lib = root.join("library");
    session::open_library(
        lib.to_str().unwrap(),
        Some(root.join("no-worker").to_str().unwrap()),
    )
    .unwrap();
    session::import_folder(root.join("photos").to_str().unwrap(), Box::new(|_| {})).unwrap();
    let items = session::timeline(None, 100).unwrap().items;
    assert_eq!(items.len(), 3);
    let vault = items[0].asset_id.clone();
    session::set_privacy(&vault, "Vault").unwrap();
    assert!(session::set_privacy(&vault, "Secret").is_err());
    assert_eq!(
        session::timeline(None, 100).unwrap().items.len(),
        2,
        "Vault leaves the timeline"
    );

    let events = Arc::new(Mutex::new(Vec::new()));
    let seen = events.clone();
    let last = session::sync_to_hub(Box::new(move |p| seen.lock().unwrap().push(p))).unwrap();
    assert!(last.finished);
    assert_eq!(
        (last.total, last.committed, last.failed),
        (2, 2, 0),
        "{last:?}"
    );
    assert!(events.lock().unwrap().len() >= 3);
    assert_eq!(hub.assets().unwrap().0.len(), 2);

    let s = session::asset_hub_state(&items[1].asset_id).unwrap();
    assert_eq!(
        (s.at_hub, s.pending, s.hub_state.as_deref()),
        (1, 0, Some("active"))
    );
    let v = session::asset_hub_state(&vault).unwrap();
    assert_eq!((v.privacy.as_str(), v.at_hub), ("Vault", 0));
    assert!(session::sync_conflicts().unwrap().is_empty());

    // Deleted at the Hub: the next run shows it, and a new revision becomes a conflict.
    let hub_asset = hub.assets().unwrap().0[0].asset_id.clone();
    hub.delete_now(&hub_asset, "local-admin:test").unwrap();
    session::sync_to_hub(Box::new(|_| {})).unwrap();
    let deleted = items
        .iter()
        .find(|i| {
            session::asset_hub_state(&i.asset_id)
                .unwrap()
                .hub_state
                .as_deref()
                == Some("tombstoned")
        })
        .expect("one asset is tombstoned at the Hub");
    std::fs::write(root.join("edit.jpg"), jpeg(9)).unwrap();
    session::add_revision(&deleted.asset_id, root.join("edit.jpg").to_str().unwrap()).unwrap();
    let r = session::sync_to_hub(Box::new(|_| {})).unwrap();
    assert_eq!((r.committed, r.conflicts), (0, 1), "{r:?}");
    let c = session::sync_conflicts().unwrap();
    assert_eq!(c[0].asset_id, deleted.asset_id);
    assert_eq!(
        session::resolve_conflict(&deleted.asset_id, false).unwrap(),
        1
    );
    assert!(session::sync_conflicts().unwrap().is_empty());

    session::close_library();
    drop(running);
    drop(hub);
    let _ = std::fs::remove_dir_all(&root);
}
