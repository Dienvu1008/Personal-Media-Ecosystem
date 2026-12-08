//! The app's pairing calls against a real Hub on the loopback interface (increment 02.1).

use pme_catalog::RevocationReason;
use pme_hub::{Hub, HubOptions, Running, SystemClock};
use std::sync::Arc;

#[test]
fn pair_check_and_revoke_through_the_app_calls() {
    let root = std::env::temp_dir().join(format!("pme-app-hub-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    // SAFETY of set_var: this test binary has one test, so no other thread reads the variable.
    unsafe { std::env::set_var("PME_DEVICE_DIR", root.join("device")) };

    let hub = Hub::open(
        &root.join("hub"),
        Arc::new(SystemClock),
        HubOptions::default(),
    )
    .unwrap();
    let running = Running::start(hub.clone(), "127.0.0.1:0".parse().unwrap()).unwrap();
    let addr = running.address.to_string();

    use rust_lib_pme_app::hub as app;
    assert_eq!(app::status().unwrap().state, "unpaired");
    assert!(app::begin_pairing("no-port", "x", "PC").is_err());

    let code = hub.start_pairing("local-admin:test").unwrap();
    let st = app::begin_pairing(&addr, &code.code, "Test PC").unwrap();
    assert_eq!(st.state, "pending");
    assert_eq!(
        st.hub_fingerprint.as_deref(),
        Some(hub.fingerprint().grouped().as_str())
    );
    let at_hub = hub.pending().unwrap();
    let device_fp = pme_identity::Fingerprint::parse_hex(&at_hub[0].fingerprint).unwrap();
    assert_eq!(st.device_fingerprint, Some(device_fp.grouped()));
    assert_eq!(app::poll_pairing().unwrap().state, "pending");
    assert_eq!(
        app::status().unwrap().state,
        "pending",
        "survives a restart of the app"
    );

    hub.confirm(&at_hub[0].device_id, "local-admin:test")
        .unwrap();
    let st = app::poll_pairing().unwrap();
    assert_eq!(st.state, "paired");
    assert_eq!(st.hub_address.as_deref(), Some(addr.as_str()));

    let st = app::check_connection().unwrap();
    assert!(st.message.unwrap().starts_with("Connected"));

    hub.revoke(
        &at_hub[0].device_id,
        RevocationReason::Lost,
        "local-admin:test",
    )
    .unwrap();
    let st = app::check_connection().unwrap();
    assert_eq!(st.state, "unpaired");
    assert!(st.message.unwrap().contains("revoked"));
    assert_eq!(app::status().unwrap().state, "unpaired");

    drop(running);
    drop(hub);
    let _ = std::fs::remove_dir_all(&root);
}
