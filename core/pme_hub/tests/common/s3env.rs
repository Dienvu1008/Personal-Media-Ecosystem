//! The S3 test target. Tests that need one read `PME_S3_ENDPOINT` (for example
//! `http://127.0.0.1:7070`, Versity Gateway with access key `pmeadmin` and secret
//! `pmeadmin-secret-123`). Without it they print why and return, unless `PME_REQUIRE_S3=1`
//! (set in CI), where a missing target is a failure.

use pme_hub::s3::S3Config;
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

pub fn target(test: &str) -> Option<S3Config> {
    let Ok(endpoint) = std::env::var("PME_S3_ENDPOINT") else {
        if std::env::var("PME_REQUIRE_S3").as_deref() == Ok("1") {
            panic!("{test}: PME_S3_ENDPOINT is not set but PME_REQUIRE_S3=1");
        }
        eprintln!("{test}: skipped, PME_S3_ENDPOINT is not set");
        return None;
    };
    let bucket = format!(
        "pme-{}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() % 1_000_000)
            .unwrap_or(0)
    );
    Some(S3Config {
        endpoint,
        region: "us-east-1".into(),
        bucket,
        access_key: std::env::var("PME_S3_ACCESS_KEY").unwrap_or_else(|_| "pmeadmin".into()),
        secret_key: std::env::var("PME_S3_SECRET_KEY")
            .unwrap_or_else(|_| "pmeadmin-secret-123".into()),
    })
}
