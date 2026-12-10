//! The S3 client against a real S3 server with Object Lock (Versity Gateway in tests).

mod common {
    pub mod s3env;
}

use pme_hub::s3::{S3, S3Error};

#[test]
fn bucket_lock_put_get_list_and_a_refused_delete() {
    let Some(cfg) = common::s3env::target("s3 client") else {
        return;
    };
    let s3 = S3::new(cfg).unwrap();
    s3.create_bucket_with_lock().unwrap();
    s3.put_default_retention(1).unwrap();
    assert_eq!(s3.versioning().unwrap(), "Enabled");
    let (enabled, mode, days) = s3.lock_configuration().unwrap();
    assert!(enabled);
    assert_eq!((mode.as_str(), days), ("COMPLIANCE", 1));

    let v = s3.put_bytes("runs/a/x", b"hello".to_vec()).unwrap();
    assert!(!v.is_empty(), "a version id");
    s3.put_bytes("runs/b/y", vec![7u8; 3 << 20]).unwrap();
    assert_eq!(s3.get_bytes("runs/a/x").unwrap(), b"hello");
    let mut keys = s3.list("runs/").unwrap();
    keys.sort();
    assert_eq!(keys, ["runs/a/x", "runs/b/y"]);
    match s3.delete("runs/a/x", Some(&v)) {
        Err(S3Error::Status { status, .. }) => assert_eq!(status, 403),
        other => panic!("a locked version was deleted: {other:?}"),
    }
    assert_eq!(s3.get_bytes("runs/a/x").unwrap(), b"hello");
    let dir = std::env::temp_dir().join(format!("pme-s3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    s3.get_to_file("runs/b/y", &dir.join("y")).unwrap();
    assert_eq!(std::fs::read(dir.join("y")).unwrap(), vec![7u8; 3 << 20]);
    let _ = std::fs::remove_dir_all(&dir);
    // A wrong secret is refused.
    let mut bad = s3.config().clone();
    bad.secret_key = "wrong".into();
    assert!(S3::new(bad).unwrap().get_bytes("runs/a/x").is_err());
}
