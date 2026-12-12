//! One async API for browser sessions: hosted providers (Steel, Browserbase, Kernel) and a local
//! Chromium. It covers session management only (create with options, the CDP websocket URL and a
//! live-view URL, get / list / close, profiles, capability flags); automation stays with
//! Playwright, Puppeteer or chromiumoxide, which connect to [`Session::cdp_url`].
//!
//! ```no_run
//! # async fn demo() -> browserharbor::Result<()> {
//! use browserharbor::{Browsers, ClientOptions, ProviderKind, SessionOptions};
//!
//! let browsers = Browsers::open(ProviderKind::Local, ClientOptions::default())?;
//! let session = browsers.launch(&SessionOptions::default()).await?;
//! println!("connect Playwright to {}", session.cdp_url().unwrap());
//! session.close().await?;
//! # Ok(())
//! # }
//! ```

pub mod browsers;
pub mod error;
#[cfg(any(feature = "steel", feature = "browserbase", feature = "kernel"))]
pub(crate) mod http;
pub mod model;
pub mod provider;
pub mod providers;

pub use browsers::{
    AUTO_ENV_VARS, Browsers, DEFAULT_CLIENT_ID, DEFAULT_MAX_DURATION, LABEL_KEY, NAME,
    SessionGuard, open, open_auto,
};
pub use error::{Error, Result};
pub use model::*;
pub use provider::{BrowserProvider, validate_common};
pub use reqwest::Method;
pub use secrecy::{ExposeSecret, SecretString};
