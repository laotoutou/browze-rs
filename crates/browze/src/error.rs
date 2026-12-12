use std::time::Duration;

use thiserror::Error;

use crate::model::ProviderKind;

/// Result alias for all operations of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Unified error type of all providers.
///
/// `Unsupported` and `InvalidOption` are raised by validation *before* any request that could
/// start a billable browser.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// The provider cannot honour this option or operation. Never silently ignored.
    #[error("{option} is not supported by {provider}")]
    Unsupported {
        provider: ProviderKind,
        option: String,
    },

    /// The option is supported, but the value is out of range or malformed.
    #[error("invalid value for {option}: {reason}")]
    InvalidOption { option: String, reason: String },

    /// Missing or inconsistent client configuration (for example no API key).
    #[error("configuration error: {0}")]
    Config(String),

    /// 401 from the provider.
    #[error("authentication failed: {0}")]
    Auth(String),

    /// 402 / 403: the feature exists but the account's plan or permissions do not allow it.
    #[error("not allowed for this account or plan: {0}")]
    Plan(String),

    /// 429 from the provider.
    #[error("rate limited: {message}")]
    RateLimited {
        retry_after: Option<Duration>,
        message: String,
    },

    /// 404, or a session / profile that does not exist.
    #[error("not found: {0}")]
    NotFound(String),

    /// Any other non-success response.
    #[error("{provider} API error {status}: {message}")]
    Api {
        provider: ProviderKind,
        status: u16,
        message: String,
    },

    /// The local browser could not be started.
    #[error("failed to launch browser: {0}")]
    Launch(String),

    /// Transport error (connect, TLS, timeout). The request URL is stripped from the message.
    #[error("http transport error: {0}")]
    Http(reqwest::Error),

    /// A response did not have the expected shape.
    #[error("failed to decode {context}: {message}")]
    Decode { context: String, message: String },

    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        Self::Http(err.without_url())
    }
}

impl Error {
    /// Shorthand for [`Error::Unsupported`].
    pub fn unsupported(provider: ProviderKind, option: impl Into<String>) -> Self {
        Self::Unsupported {
            provider,
            option: option.into(),
        }
    }

    /// Shorthand for [`Error::InvalidOption`].
    pub fn invalid(option: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidOption {
            option: option.into(),
            reason: reason.into(),
        }
    }

    #[allow(dead_code)] // unused with only the local provider
    pub(crate) fn decode(context: impl Into<String>, message: impl std::fmt::Display) -> Self {
        Self::Decode {
            context: context.into(),
            message: message.to_string(),
        }
    }

    /// A short machine-readable name of the variant (`"unsupported"`, `"not_found"`, ...), used
    /// by the bindings and the CLI's JSON output.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unsupported { .. } => "unsupported",
            Self::InvalidOption { .. } => "invalid_option",
            Self::Config(_) => "config",
            Self::Auth(_) => "auth",
            Self::Plan(_) => "plan",
            Self::RateLimited { .. } => "rate_limited",
            Self::NotFound(_) => "not_found",
            Self::Api { .. } => "api",
            Self::Launch(_) => "launch",
            Self::Http(_) => "http",
            Self::Decode { .. } => "decode",
            Self::Io(_) => "io",
        }
    }
}
