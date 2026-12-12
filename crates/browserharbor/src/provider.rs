//! The provider trait and the validation every provider shares.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::Method;
use secrecy::SecretString;
use serde_json::Value;

use crate::error::{Error, Result};
use crate::model::{
    Capabilities, ListFilter, LiveViewMode, Profile, ProfileRef, ProviderKind, Proxy, Session,
    SessionOptions,
};

/// One browser provider. Implemented per provider (behind its Cargo feature); also implementable
/// outside this crate and wrapped with [`Browsers::from_provider`](crate::Browsers::from_provider).
///
/// Implementations must call [`BrowserProvider::validate`] at the start of `create_session`, so
/// that an option the provider cannot honour fails before any billable request.
#[async_trait]
pub trait BrowserProvider: Send + Sync + 'static {
    fn kind(&self) -> ProviderKind;

    fn capabilities(&self) -> &Capabilities;

    /// Check `opts` against [`capabilities`](Self::capabilities) and the provider's value ranges.
    /// The default runs [`validate_common`].
    fn validate(&self, opts: &SessionOptions) -> Result<()> {
        validate_common(self.kind(), self.capabilities(), opts)
    }

    async fn create_session(&self, opts: &SessionOptions) -> Result<Session>;

    async fn get_session(&self, id: &str) -> Result<Session>;

    async fn list_sessions(&self, filter: &ListFilter) -> Result<Vec<Session>>;

    /// Stop the session. Closing a session that is already stopped is not an error where the
    /// provider allows it.
    async fn close_session(&self, id: &str) -> Result<()>;

    /// Best-effort synchronous close, used from `Drop`. Returns `true` if the session was closed
    /// (the local provider kills its process); hosted providers return `false` and the caller
    /// falls back to an asynchronous close.
    fn close_now(&self, _id: &str) -> bool {
        false
    }

    /// A live-view URL for the session.
    async fn live_view(&self, id: &str, mode: LiveViewMode) -> Result<SecretString> {
        let _ = (id, mode);
        Err(Error::unsupported(self.kind(), "live_view"))
    }

    async fn extend_session(&self, id: &str, by: Duration) -> Result<()> {
        let _ = (id, by);
        Err(Error::unsupported(self.kind(), "extend_session"))
    }

    async fn create_profile(&self, name: Option<&str>) -> Result<Profile> {
        let _ = name;
        Err(Error::unsupported(self.kind(), "create_profile"))
    }

    async fn get_profile(&self, profile: &ProfileRef) -> Result<Profile> {
        let _ = profile;
        Err(Error::unsupported(self.kind(), "get_profile"))
    }

    async fn list_profiles(&self) -> Result<Vec<Profile>> {
        Err(Error::unsupported(self.kind(), "list_profiles"))
    }

    async fn delete_profile(&self, profile: &ProfileRef) -> Result<()> {
        let _ = profile;
        Err(Error::unsupported(self.kind(), "delete_profile"))
    }

    /// Raw API call relative to the provider's base URL (escape hatch for endpoints this crate
    /// does not wrap).
    async fn request_json(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value> {
        let _ = (method, path, body);
        Err(Error::unsupported(self.kind(), "request_json"))
    }
}

/// The checks every provider shares: each `Some` option must be backed by a capability.
pub fn validate_common(
    kind: ProviderKind,
    caps: &Capabilities,
    opts: &SessionOptions,
) -> Result<()> {
    let unsupported = |option: &str| Err(Error::unsupported(kind, option));
    if opts.max_duration.is_some() && !caps.max_duration {
        return unsupported("max_duration");
    }
    if opts.idle_timeout.is_some() && !caps.idle_timeout {
        return unsupported("idle_timeout");
    }
    for (name, value) in [
        ("max_duration", opts.max_duration),
        ("idle_timeout", opts.idle_timeout),
    ] {
        if value.is_some_and(|d| d.is_zero()) {
            return Err(Error::invalid(name, "must be greater than zero"));
        }
    }
    if opts.keep_alive == Some(false) && !caps.keep_alive_flag {
        return unsupported("keep_alive=false (sessions always survive a CDP disconnect here)");
    }
    if let Some(viewport) = opts.viewport {
        if !caps.viewport {
            return unsupported("viewport");
        }
        if viewport.width == 0 || viewport.height == 0 {
            return Err(Error::invalid("viewport", "width and height must be > 0"));
        }
    }
    if opts.headless.is_some() && !caps.headless_choice {
        return unsupported("headless");
    }
    if let Some(region) = &opts.region {
        if caps.regions.is_empty() {
            return unsupported("region");
        }
        if !caps.regions.contains(&region.as_str()) {
            return Err(Error::invalid(
                "region",
                format!("'{region}' (expected one of: {})", caps.regions.join(", ")),
            ));
        }
    }
    match &opts.proxy {
        Some(Proxy::Managed { .. }) if !caps.managed_proxy_geo => {
            return unsupported("proxy (managed)");
        }
        Some(Proxy::Custom { server, .. }) => {
            if !caps.custom_proxy {
                return unsupported("proxy (custom)");
            }
            if url::Url::parse(server).is_err() {
                return Err(Error::invalid(
                    "proxy.server",
                    format!("'{server}' is not a URL (expected scheme://host:port)"),
                ));
            }
        }
        _ => {}
    }
    if opts.stealth == Some(true) && !caps.stealth {
        return unsupported("stealth");
    }
    if opts.solve_captchas == Some(true) && !caps.captcha_solving {
        return unsupported("solve_captchas");
    }
    if let Some(profile) = &opts.profile {
        if !caps.profiles {
            return unsupported("profile");
        }
        match &profile.profile {
            Some(ProfileRef::Name(_)) if !caps.profile_by_name => {
                return unsupported("profile by name (use the profile id)");
            }
            None if !profile.persist => {
                return Err(Error::invalid(
                    "profile",
                    "give a profile, or set persist to save the session as a new profile",
                ));
            }
            None if !caps.profile_from_session => {
                return unsupported("profile.persist without a profile");
            }
            _ => {}
        }
    }
    if opts.record == Some(true) && caps.recording.is_none() {
        return unsupported("record");
    }
    if !opts.extension_ids.is_empty() && !caps.extensions {
        return unsupported("extension_ids");
    }
    if !opts.labels.is_empty() && !caps.labels {
        return unsupported("labels");
    }
    if let Some(start_url) = &opts.start_url {
        if !caps.start_url {
            return unsupported("start_url");
        }
        if url::Url::parse(start_url).is_err() {
            return Err(Error::invalid(
                "start_url",
                format!("'{start_url}' is not a URL"),
            ));
        }
    }
    if !(opts.extra.is_null() || opts.extra.is_object()) {
        return Err(Error::invalid("extra", "must be a JSON object"));
    }
    Ok(())
}

#[cfg_attr(
    not(any(feature = "steel", feature = "browserbase", feature = "kernel")),
    allow(unused_imports)
)]
pub(crate) use helpers::*;

/// JSON helpers of the hosted providers.
mod helpers {
    #![cfg_attr(
        not(any(feature = "steel", feature = "browserbase", feature = "kernel")),
        allow(dead_code)
    )]

    use std::collections::BTreeMap;
    use std::time::Duration;

    use secrecy::SecretString;
    use serde_json::Value;

    use crate::error::{Error, Result};

    /// Deep-merge `extra` into `body` (objects merge key by key, everything else replaces).
    pub(crate) fn merge_extra(body: &mut Value, extra: &Value) {
        match (body, extra) {
            (Value::Object(target), Value::Object(source)) => {
                for (key, value) in source {
                    match target.get_mut(key) {
                        Some(existing) if existing.is_object() && value.is_object() => {
                            merge_extra(existing, value);
                        }
                        _ => {
                            target.insert(key.clone(), value.clone());
                        }
                    }
                }
            }
            (target, source) if !source.is_null() => *target = source.clone(),
            _ => {}
        }
    }

    /// Flat JSON object -> string labels (numbers and booleans are stringified, other values skipped).
    pub(crate) fn labels_from(value: Option<&Value>) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        if let Some(Value::Object(map)) = value {
            for (k, v) in map {
                let s = match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    _ => continue,
                };
                out.insert(k.clone(), s);
            }
        }
        out
    }

    pub(crate) fn str_field(value: &Value, key: &str) -> Option<String> {
        value.get(key).and_then(Value::as_str).map(str::to_string)
    }

    pub(crate) fn time_field(value: &Value, key: &str) -> Option<chrono::DateTime<chrono::Utc>> {
        value
            .get(key)
            .and_then(Value::as_str)
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&chrono::Utc))
    }

    pub(crate) fn secret_field(value: &Value, key: &str) -> Option<SecretString> {
        value
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(|s| SecretString::from(s.to_string()))
    }

    pub(crate) fn required_id(value: &Value, key: &str, context: &str) -> Result<String> {
        str_field(value, key).ok_or_else(|| Error::decode(context, format!("missing '{key}'")))
    }

    /// Duration as whole units, rounded up, at least 1.
    pub(crate) fn ceil_units(d: Duration, unit: Duration) -> u64 {
        let units = d.as_nanos().div_ceil(unit.as_nanos());
        u64::try_from(units).unwrap_or(u64::MAX).max(1)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn merge_extra_is_deep() {
        let mut body = json!({"a": 1, "nested": {"x": 1, "y": 2}});
        merge_extra(&mut body, &json!({"b": 2, "nested": {"y": 3, "z": 4}}));
        assert_eq!(
            body,
            json!({"a": 1, "b": 2, "nested": {"x": 1, "y": 3, "z": 4}})
        );
    }

    #[test]
    fn ceil_units_rounds_up() {
        assert_eq!(
            ceil_units(Duration::from_millis(1500), Duration::from_secs(1)),
            2
        );
        assert_eq!(
            ceil_units(Duration::from_millis(1), Duration::from_secs(1)),
            1
        );
        assert_eq!(
            ceil_units(Duration::from_secs(60), Duration::from_secs(60)),
            1
        );
    }

    #[test]
    fn labels_are_stringified() {
        let labels = labels_from(Some(&json!({"a": "x", "n": 3, "b": true, "o": {}})));
        assert_eq!(labels.len(), 3);
        assert_eq!(labels["n"], "3");
    }
}
