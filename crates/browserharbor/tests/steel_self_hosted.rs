//! Integration test against a self-hosted `steel-browser` (same session API as Steel cloud, no
//! account). Runs only when `STEEL_SELF_HOSTED_URL` points at one, e.g.
//!
//! ```text
//! docker run -d --rm -p 3000:3000 -p 9223:9223 ghcr.io/steel-dev/steel-browser
//! STEEL_SELF_HOSTED_URL=http://localhost:3000 cargo test -p browserharbor --test steel_self_hosted
//! ```
//!
//! steel-browser runs one session at a time and ignores `metadata`, so label filters find
//! nothing there; `close_all` still works.

#![cfg(feature = "steel")]

mod common;

use browserharbor::{
    Browsers, ClientOptions, ListFilter, ProviderKind, SessionOptions, SessionStatus, Viewport,
};
use common::cdp_browser_version;

#[tokio::test]
async fn session_lifecycle_against_steel_browser() {
    let Ok(base) = std::env::var("STEEL_SELF_HOSTED_URL") else {
        eprintln!("SKIPPED: STEEL_SELF_HOSTED_URL is not set");
        return;
    };
    let browsers = Browsers::open(
        ProviderKind::Steel,
        ClientOptions::default().with_base_url(base),
    )
    .unwrap();
    let session = browsers
        .launch(&SessionOptions::default().with_viewport(Viewport::new(1024, 768)))
        .await
        .unwrap();
    assert_eq!(session.status, SessionStatus::Running);
    let url = session.cdp_url().unwrap().to_string();
    let version = tokio::task::spawn_blocking(move || cdp_browser_version(&url))
        .await
        .unwrap()
        .unwrap();
    assert!(version["result"]["product"].is_string(), "{version}");

    let fetched = browsers.get_session(&session.id).await.unwrap();
    assert_eq!(fetched.status, SessionStatus::Running);
    let active = browsers.list_sessions(&ListFilter::active()).await.unwrap();
    assert!(active.iter().any(|s| s.id == session.id));

    session.close().await.unwrap();
    let after = browsers.get_session(&session.id).await.unwrap();
    assert_eq!(after.status, SessionStatus::Stopped);
    assert!(
        browsers
            .list_sessions(&ListFilter::active())
            .await
            .unwrap()
            .is_empty(),
        "a session is still live after close"
    );

    // close_all on a fresh session.
    let again = browsers.launch(&SessionOptions::default()).await.unwrap();
    let closed = browsers.close_all().await.unwrap();
    assert_eq!(closed, vec![again.id.clone()]);
    again.detach();
}
