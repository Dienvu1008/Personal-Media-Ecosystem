//! Binding logic tests without Flutter (decision U8). One test function, because the session is a
//! process-wide singleton.

use rust_lib_pme_app::session::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn worker() -> PathBuf {
    // The worker built by the core workspace; tests skip metadata if it is missing.
    let name = if cfg!(windows) {
        "pme_worker.exe"
    } else {
        "pme_worker"
    };
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../core/target/debug")
        .join(name)
}

fn jpeg(seed: u8) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
    v.extend((0..2000u32).map(|i| (i as u8).wrapping_mul(seed)));
    v
}

#[test]
fn a_session_from_open_to_posture() {
    let root = std::env::temp_dir().join(format!("pme app session {}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let src = root.join("photos");
    fs::create_dir_all(src.join("sub")).unwrap();
    for i in 1..=4u8 {
        fs::write(src.join(format!("p{i}.jpg")), jpeg(i)).unwrap();
    }
    fs::write(src.join("sub").join("notes.txt"), b"not media").unwrap();
    let lib = root.join("library");

    // Nothing open yet.
    assert!(timeline(None, 10).is_err());
    assert!(import_folder(src.to_str().unwrap(), Box::new(|_| {})).is_err());

    let info = open_library(lib.to_str().unwrap(), Some(worker().to_str().unwrap())).unwrap();
    assert_eq!(library_path().unwrap(), info.path);

    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let last = import_folder(
        src.to_str().unwrap(),
        Box::new(move |p| sink.lock().unwrap().push(p)),
    )
    .unwrap();
    let events = events.lock().unwrap().clone();
    assert_eq!(events.len(), 7, "start, five files, final: {events:#?}");
    assert_eq!((events[0].total, events[0].done), (5, 0));
    assert!(events.last().unwrap().finished && !events[5].finished);
    assert_eq!(*events.last().unwrap(), last);
    assert_eq!(
        (last.imported, last.skipped_not_media, last.failed),
        (4, 1, 0)
    );

    let page = timeline(None, 3).unwrap();
    assert_eq!(page.items.len(), 3);
    let rest = timeline(page.next.as_deref(), 3).unwrap();
    assert_eq!((rest.items.len(), rest.next.as_deref()), (1, None));
    let item = &page.items[0];
    assert_eq!((item.kind.as_str(), item.revisions), ("photo", 1));
    assert_eq!(item.captured_label.as_deref(), Some("from file time"));

    // A revision through the writer thread, then visible to the reader.
    let edited = root.join("edited.jpg");
    fs::write(&edited, jpeg(99)).unwrap();
    assert_eq!(
        add_revision(&item.asset_id, edited.to_str().unwrap()).unwrap(),
        2
    );
    let revs = revisions(&item.asset_id).unwrap();
    assert_eq!(revs.len(), 2);
    assert!(revs[0].is_original && !revs[1].is_original);
    assert_eq!(revs[1].provenance, "edited-or-exported-source");
    assert!(add_revision("no-such-asset", edited.to_str().unwrap()).is_err());

    let p = posture().unwrap();
    assert_eq!((p.timeline_assets, p.stored_objects), (4, 5));
    assert_eq!(p.statements.len(), 4);
    assert_eq!(p.tiers[0].below_minimum, 4);
    assert!(p.audit_chain_ok);

    // A second open of the same library replaces the session (the writer is released first).
    open_library(lib.to_str().unwrap(), Some(worker().to_str().unwrap())).unwrap();
    assert_eq!(timeline(None, 10).unwrap().items.len(), 4);
    close_library();
    assert!(posture().is_err());
    assert!(open_library(root.join("photos").join("p1.jpg").to_str().unwrap(), None).is_err());
    close_library();
    let _ = fs::remove_dir_all(&root);
}
