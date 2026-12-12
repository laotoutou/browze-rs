//! Async Python bindings (`browserharbor_rs._browserharbor_rs`).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use browserharbor::{
    Browsers, ClientOptions, Error, ExposeSecret, ListFilter, LiveViewMode, LocalEngine,
    LocalOptions, Method, Profile, ProfileRef, ProviderKind, Session, SessionGuard, SessionOptions,
};
use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyResourceWarning, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

create_exception!(
    browserharbor_rs,
    BrowserHarborError,
    PyException,
    "Base class of all errors."
);
create_exception!(
    browserharbor_rs,
    UnsupportedError,
    BrowserHarborError,
    "The provider cannot honour this option or operation (raised before anything is started)."
);
create_exception!(
    browserharbor_rs,
    InvalidOptionError,
    BrowserHarborError,
    "An option value is out of range or malformed."
);
create_exception!(
    browserharbor_rs,
    ConfigError,
    BrowserHarborError,
    "Missing or inconsistent configuration (for example no API key)."
);
create_exception!(
    browserharbor_rs,
    AuthError,
    BrowserHarborError,
    "The provider rejected the API key (401)."
);
create_exception!(
    browserharbor_rs,
    PlanError,
    BrowserHarborError,
    "Not allowed for this account or plan (402 / 403)."
);
create_exception!(
    browserharbor_rs,
    RateLimitError,
    BrowserHarborError,
    "Rate limited (429)."
);
create_exception!(
    browserharbor_rs,
    NotFoundError,
    BrowserHarborError,
    "Session or profile not found."
);
create_exception!(
    browserharbor_rs,
    ApiError,
    BrowserHarborError,
    "Other error response of the provider."
);
create_exception!(
    browserharbor_rs,
    LaunchError,
    BrowserHarborError,
    "The local browser could not be started."
);

fn to_py(err: Error) -> PyErr {
    let msg = err.to_string();
    match err {
        Error::Unsupported { .. } => UnsupportedError::new_err(msg),
        Error::InvalidOption { .. } => InvalidOptionError::new_err(msg),
        Error::Config(_) => ConfigError::new_err(msg),
        Error::Auth(_) => AuthError::new_err(msg),
        Error::Plan(_) => PlanError::new_err(msg),
        Error::RateLimited { .. } => RateLimitError::new_err(msg),
        Error::NotFound(_) => NotFoundError::new_err(msg),
        Error::Api { .. } => ApiError::new_err(msg),
        Error::Launch(_) => LaunchError::new_err(msg),
        _ => BrowserHarborError::new_err(msg),
    }
}

/// Python object -> JSON value (through the `json` module).
fn py_to_json(obj: &Bound<'_, PyAny>) -> PyResult<serde_json::Value> {
    let text: String = obj
        .py()
        .import("json")?
        .call_method1("dumps", (obj,))?
        .extract()?;
    serde_json::from_str(&text).map_err(|e| PyValueError::new_err(e.to_string()))
}

/// JSON value -> Python object (through the `json` module).
fn json_to_py<'py>(py: Python<'py>, value: &serde_json::Value) -> PyResult<Bound<'py, PyAny>> {
    py.import("json")?
        .call_method1("loads", (value.to_string(),))
}

fn secs(name: &str, value: Option<f64>) -> PyResult<Option<Duration>> {
    value
        .map(|s| {
            Duration::try_from_secs_f64(s).map_err(|_| {
                PyValueError::new_err(format!("{name} must be a non-negative number of seconds"))
            })
        })
        .transpose()
}

fn profile_ref(id: Option<String>, name: Option<String>) -> PyResult<ProfileRef> {
    match (id, name) {
        (Some(id), None) => Ok(ProfileRef::Id(id)),
        (None, Some(name)) => Ok(ProfileRef::Name(name)),
        _ => Err(PyValueError::new_err("give exactly one of id= or name=")),
    }
}

#[allow(clippy::too_many_arguments)]
fn client_options(
    api_key: Option<String>,
    base_url: Option<String>,
    project_id: Option<String>,
    http_timeout: Option<f64>,
    client_id: Option<String>,
    chrome: Option<PathBuf>,
    engine: Option<String>,
    no_sandbox: bool,
    profiles_dir: Option<PathBuf>,
    browser_args: Option<Vec<String>>,
    launch_timeout: Option<f64>,
) -> PyResult<ClientOptions> {
    let mut opts = ClientOptions::default();
    opts.api_key = api_key.map(Into::into);
    opts.base_url = base_url;
    opts.project_id = project_id;
    opts.http_timeout = secs("http_timeout", http_timeout)?;
    opts.client_id = client_id;
    let mut local = LocalOptions::default();
    local.binary = chrome;
    if let Some(engine) = engine {
        local.engine = engine.parse::<LocalEngine>().map_err(to_py)?;
    }
    local.no_sandbox = no_sandbox;
    local.profiles_dir = profiles_dir;
    local.args = browser_args.unwrap_or_default();
    local.launch_timeout = secs("launch_timeout", launch_timeout)?;
    opts.local = local;
    Ok(opts)
}

/// Open a provider: "local", "steel", "browserbase" or "kernel". API keys default to the
/// provider's environment variable (never sent to a custom `base_url`).
#[pyfunction]
#[pyo3(signature = (provider, *, api_key=None, base_url=None, project_id=None, http_timeout=None, client_id=None, chrome=None, engine=None, no_sandbox=false, profiles_dir=None, browser_args=None, launch_timeout=None))]
#[allow(clippy::too_many_arguments)]
fn open(
    provider: &str,
    api_key: Option<String>,
    base_url: Option<String>,
    project_id: Option<String>,
    http_timeout: Option<f64>,
    client_id: Option<String>,
    chrome: Option<PathBuf>,
    engine: Option<String>,
    no_sandbox: bool,
    profiles_dir: Option<PathBuf>,
    browser_args: Option<Vec<String>>,
    launch_timeout: Option<f64>,
) -> PyResult<PyBrowsers> {
    let kind: ProviderKind = provider.parse().map_err(to_py)?;
    let opts = client_options(
        api_key,
        base_url,
        project_id,
        http_timeout,
        client_id,
        chrome,
        engine,
        no_sandbox,
        profiles_dir,
        browser_args,
        launch_timeout,
    )?;
    Browsers::open(kind, opts)
        .map(|inner| PyBrowsers { inner })
        .map_err(to_py)
}

/// The first provider with an API key in the environment (STEEL_API_KEY, BROWSERBASE_API_KEY,
/// KERNEL_API_KEY), else the local provider if a Chrome / Chromium is installed.
#[pyfunction]
#[pyo3(signature = (*, project_id=None, http_timeout=None, client_id=None, chrome=None, engine=None, no_sandbox=false, profiles_dir=None, browser_args=None, launch_timeout=None))]
#[allow(clippy::too_many_arguments)]
fn open_auto(
    project_id: Option<String>,
    http_timeout: Option<f64>,
    client_id: Option<String>,
    chrome: Option<PathBuf>,
    engine: Option<String>,
    no_sandbox: bool,
    profiles_dir: Option<PathBuf>,
    browser_args: Option<Vec<String>>,
    launch_timeout: Option<f64>,
) -> PyResult<PyBrowsers> {
    let opts = client_options(
        None,
        None,
        project_id,
        http_timeout,
        client_id,
        chrome,
        engine,
        no_sandbox,
        profiles_dir,
        browser_args,
        launch_timeout,
    )?;
    Browsers::open_auto(opts)
        .map(|inner| PyBrowsers { inner })
        .map_err(to_py)
}

/// Session options from keyword arguments (all optional).
#[derive(Default)]
struct OptionArgs {
    max_duration: Option<f64>,
    idle_timeout: Option<f64>,
    keep_alive: Option<bool>,
    viewport: Option<(u32, u32)>,
    headless: Option<bool>,
    region: Option<String>,
    proxy: Option<Py<PyAny>>,
    stealth: Option<bool>,
    solve_captchas: Option<bool>,
    profile: Option<String>,
    profile_id: Option<String>,
    persist_profile: bool,
    record: Option<bool>,
    extension_ids: Option<Vec<String>>,
    labels: Option<std::collections::BTreeMap<String, String>>,
    start_url: Option<String>,
    extra: Option<Py<PyAny>>,
}

const OPTION_NAMES: &[&str] = &[
    "max_duration",
    "idle_timeout",
    "keep_alive",
    "viewport",
    "headless",
    "region",
    "proxy",
    "stealth",
    "solve_captchas",
    "profile",
    "profile_id",
    "persist_profile",
    "record",
    "extension_ids",
    "labels",
    "start_url",
    "extra",
];

fn session_options(py: Python<'_>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<SessionOptions> {
    let mut a = OptionArgs::default();
    if let Some(kwargs) = kwargs {
        for (key, value) in kwargs.iter() {
            let key: String = key.extract()?;
            if !OPTION_NAMES.contains(&key.as_str()) {
                return Err(pyo3::exceptions::PyTypeError::new_err(format!(
                    "unknown session option '{key}'"
                )));
            }
            if value.is_none() && key != "persist_profile" {
                continue;
            }
            match key.as_str() {
                "max_duration" => a.max_duration = Some(value.extract()?),
                "idle_timeout" => a.idle_timeout = Some(value.extract()?),
                "keep_alive" => a.keep_alive = Some(value.extract()?),
                "viewport" => a.viewport = Some(value.extract()?),
                "headless" => a.headless = Some(value.extract()?),
                "region" => a.region = Some(value.extract()?),
                "proxy" => a.proxy = Some(value.unbind()),
                "stealth" => a.stealth = Some(value.extract()?),
                "solve_captchas" => a.solve_captchas = Some(value.extract()?),
                "profile" => a.profile = Some(value.extract()?),
                "profile_id" => a.profile_id = Some(value.extract()?),
                "persist_profile" => a.persist_profile = value.is_truthy()?,
                "record" => a.record = Some(value.extract()?),
                "extension_ids" => a.extension_ids = Some(value.extract()?),
                "labels" => a.labels = Some(value.extract()?),
                "start_url" => a.start_url = Some(value.extract()?),
                "extra" => a.extra = Some(value.unbind()),
                _ => unreachable!(),
            }
        }
    }
    let mut o = SessionOptions::default();
    o.max_duration = secs("max_duration", a.max_duration)?;
    o.idle_timeout = secs("idle_timeout", a.idle_timeout)?;
    o.keep_alive = a.keep_alive;
    o.viewport = a.viewport.map(|(w, h)| browserharbor::Viewport::new(w, h));
    o.headless = a.headless;
    o.region = a.region;
    if let Some(proxy) = a.proxy {
        let value = py_to_json(proxy.bind(py))?;
        o.proxy = Some(serde_json::from_value(value).map_err(|e| {
            PyValueError::new_err(format!(
                "proxy: {e} (expected {{'type': 'managed'|'custom'|'off', ...}})"
            ))
        })?);
    }
    o.stealth = a.stealth;
    o.solve_captchas = a.solve_captchas;
    o.profile = match (a.profile_id, a.profile) {
        (Some(_), Some(_)) => {
            return Err(PyValueError::new_err("give either profile= or profile_id="));
        }
        (Some(id), None) => Some(browserharbor::ProfileUse::id(id, a.persist_profile)),
        (None, Some(name)) => Some(browserharbor::ProfileUse::name(name, a.persist_profile)),
        (None, None) if a.persist_profile => Some(browserharbor::ProfileUse::new_from_session()),
        (None, None) => None,
    };
    o.record = a.record;
    o.extension_ids = a.extension_ids.unwrap_or_default();
    o.labels = a.labels.unwrap_or_default();
    o.start_url = a.start_url;
    if let Some(extra) = a.extra {
        o.extra = py_to_json(extra.bind(py))?;
    }
    Ok(o)
}

/// A configured provider.
#[pyclass(name = "Browsers", module = "browserharbor_rs", frozen)]
struct PyBrowsers {
    inner: Browsers,
}

#[pymethods]
impl PyBrowsers {
    #[getter]
    fn provider(&self) -> &'static str {
        self.inner.kind().as_str()
    }

    #[getter]
    fn client_id(&self) -> &str {
        self.inner.client_id()
    }

    /// Capability flags (dict).
    #[getter]
    fn capabilities<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let value = serde_json::to_value(self.inner.capabilities())
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        json_to_py(py, &value)
    }

    fn __repr__(&self) -> String {
        format!(
            "<Browsers provider={} client_id={}>",
            self.inner.kind(),
            self.inner.client_id()
        )
    }

    /// Check session options without starting anything.
    #[pyo3(signature = (**kwargs))]
    fn validate(&self, py: Python<'_>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<()> {
        let opts = session_options(py, kwargs)?;
        self.inner.validate(&opts).map_err(to_py)
    }

    /// Start a session. Use as `async with browsers.launch(...) as session:` or
    /// `session = await browsers.launch(...)`.
    #[pyo3(signature = (**kwargs))]
    fn launch(&self, py: Python<'_>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<PyLaunch> {
        let opts = session_options(py, kwargs)?;
        Ok(PyLaunch {
            browsers: self.inner.clone(),
            opts,
            session: std::sync::Mutex::new(None),
        })
    }

    /// Start a session without ownership: it is not closed when the object goes away.
    #[pyo3(signature = (**kwargs))]
    fn create_session<'py>(
        &self,
        py: Python<'py>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let opts = session_options(py, kwargs)?;
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let s = b.create_session(&opts).await.map_err(to_py)?;
            Ok(PySession::view(b, s))
        })
    }

    fn get_session<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let s = b.get_session(&id).await.map_err(to_py)?;
            Ok(PySession::view(b, s))
        })
    }

    /// List sessions (active ones unless `all`).
    #[pyo3(signature = (*, all=false, labels=None, limit=None))]
    fn list_sessions<'py>(
        &self,
        py: Python<'py>,
        all: bool,
        labels: Option<std::collections::BTreeMap<String, String>>,
        limit: Option<usize>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        let mut filter = if all {
            ListFilter::all()
        } else {
            ListFilter::active()
        };
        filter.labels = labels.unwrap_or_default();
        filter.limit = limit;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = b.list_sessions(&filter).await.map_err(to_py)?;
            Ok(list
                .into_iter()
                .map(|s| PySession::view(b.clone(), s))
                .collect::<Vec<_>>())
        })
    }

    fn close_session<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            b.close_session(&id).await.map_err(to_py)
        })
    }

    /// Close every active session of the account / provider. Returns the closed ids.
    fn close_all<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(
            py,
            async move { b.close_all().await.map_err(to_py) },
        )
    }

    /// Close the active sessions carrying all `labels` (default: this client's label).
    #[pyo3(signature = (labels=None))]
    fn reap<'py>(
        &self,
        py: Python<'py>,
        labels: Option<std::collections::BTreeMap<String, String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            b.reap(labels.as_ref()).await.map_err(to_py)
        })
    }

    #[pyo3(signature = (id, *, read_only=false))]
    fn live_view<'py>(
        &self,
        py: Python<'py>,
        id: String,
        read_only: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        let mode = if read_only {
            LiveViewMode::ReadOnly
        } else {
            LiveViewMode::Interactive
        };
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let url = b.live_view(&id, mode).await.map_err(to_py)?;
            Ok(url.expose_secret().to_string())
        })
    }

    #[pyo3(signature = (name=None))]
    fn create_profile<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            b.create_profile(name.as_deref())
                .await
                .map(PyProfile::from)
                .map_err(to_py)
        })
    }

    #[pyo3(signature = (*, id=None, name=None))]
    fn get_profile<'py>(
        &self,
        py: Python<'py>,
        id: Option<String>,
        name: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let r = profile_ref(id, name)?;
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            b.get_profile(&r).await.map(PyProfile::from).map_err(to_py)
        })
    }

    fn list_profiles<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = b.list_profiles().await.map_err(to_py)?;
            Ok(list.into_iter().map(PyProfile::from).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (*, id=None, name=None))]
    fn delete_profile<'py>(
        &self,
        py: Python<'py>,
        id: Option<String>,
        name: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let r = profile_ref(id, name)?;
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            b.delete_profile(&r).await.map_err(to_py)
        })
    }

    /// The profile called `name`, created if missing (providers with named profiles).
    fn ensure_profile<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
        let b = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            b.ensure_profile(&name)
                .await
                .map(PyProfile::from)
                .map_err(to_py)
        })
    }

    /// Raw API call relative to the provider's base URL; returns the decoded JSON.
    #[pyo3(signature = (method, path, body=None))]
    fn request_json<'py>(
        &self,
        py: Python<'py>,
        method: &str,
        path: String,
        body: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let method = Method::from_bytes(method.to_ascii_uppercase().as_bytes())
            .map_err(|_| PyValueError::new_err(format!("invalid HTTP method '{method}'")))?;
        let body = body.map(py_to_json).transpose()?;
        let b = self.inner.clone();
        let fut = pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let value = b.request_json(method, &path, body).await.map_err(to_py)?;
            Ok(value.to_string())
        })?;
        // Decode the JSON text once the call resolves.
        let loads = py.import("json")?.getattr("loads")?;
        py.import("browserharbor_rs._helpers")?
            .call_method1("map_awaitable", (fut, loads))
    }
}

/// Awaitable and async context manager returned by `Browsers.launch()`.
#[pyclass(name = "Launch", module = "browserharbor_rs", frozen)]
struct PyLaunch {
    browsers: Browsers,
    opts: SessionOptions,
    session: std::sync::Mutex<Option<Py<PySession>>>,
}

impl PyLaunch {
    fn start<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let b = self.browsers.clone();
        let opts = self.opts.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let guard = b.launch(&opts).await.map_err(to_py)?;
            Ok(PySession::new_owned(b, guard))
        })
    }
}

#[pymethods]
impl PyLaunch {
    fn __await__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.start(py)?.call_method0("__await__")
    }

    fn __aenter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let fut = slf.get().start(py)?;
        let store = slf.getattr("_store")?;
        py.import("browserharbor_rs._helpers")?
            .call_method1("map_awaitable", (fut, store))
    }

    fn _store(&self, py: Python<'_>, session: Py<PySession>) -> Py<PySession> {
        let mut slot = self
            .session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *slot = Some(session.clone_ref(py));
        session
    }

    #[pyo3(signature = (*_args))]
    fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _args: &Bound<'py, PyTuple>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let session = self
            .session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        match session {
            Some(s) => s.bind(py).get().close(py),
            None => pyo3_async_runtimes::tokio::future_into_py(py, async { Ok(()) }),
        }
    }
}

/// A browser session. Owned sessions (from `launch()`) are closed by `close()`, by leaving
/// `async with`, and as a fallback when garbage-collected (with a `ResourceWarning`).
#[pyclass(name = "Session", module = "browserharbor_rs", frozen)]
struct PySession {
    browsers: Browsers,
    session: Session,
    guard: Option<Arc<SessionGuard>>,
}

impl PySession {
    fn view(browsers: Browsers, session: Session) -> Self {
        Self {
            browsers,
            session,
            guard: None,
        }
    }

    fn new_owned(browsers: Browsers, guard: SessionGuard) -> Self {
        Self {
            browsers,
            session: guard.session().clone(),
            guard: Some(Arc::new(guard)),
        }
    }
}

#[pymethods]
impl PySession {
    #[getter]
    fn id(&self) -> &str {
        &self.session.id
    }

    #[getter]
    fn provider(&self) -> &'static str {
        self.session.provider.as_str()
    }

    #[getter]
    fn status(&self) -> &str {
        self.session.status.as_str()
    }

    /// CDP websocket URL (contains an access token).
    #[getter]
    fn cdp_url(&self) -> Option<&str> {
        self.session.cdp_url()
    }

    /// Live-view URL if the provider returned one with the session (contains an access token).
    #[getter]
    fn live_view_url(&self) -> Option<&str> {
        self.session.live_view_url()
    }

    #[getter]
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.session.created_at
    }

    #[getter]
    fn expires_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.session.expires_at
    }

    #[getter]
    fn profile_id(&self) -> Option<&str> {
        self.session.profile_id.as_deref()
    }

    #[getter]
    fn labels(&self) -> std::collections::BTreeMap<String, String> {
        self.session.labels.clone()
    }

    /// The untouched provider response (contains the URLs with their tokens).
    #[getter]
    fn raw<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        json_to_py(py, &self.session.raw)
    }

    /// Whether this object owns the session (it closes it).
    #[getter]
    fn owned(&self) -> bool {
        self.guard.as_ref().is_some_and(|g| g.is_owned_open())
    }

    #[getter]
    fn closed(&self) -> bool {
        self.guard.as_ref().is_some_and(|g| g.is_closed())
    }

    /// JSON-like dict; URLs redacted unless `reveal`.
    #[pyo3(signature = (*, reveal=false))]
    fn to_dict<'py>(&self, py: Python<'py>, reveal: bool) -> PyResult<Bound<'py, PyAny>> {
        json_to_py(py, &self.session.to_json(reveal))
    }

    fn __repr__(&self) -> String {
        format!(
            "<Session provider={} id={} status={} cdp_url=[redacted]>",
            self.session.provider, self.session.id, self.session.status
        )
    }

    /// Close (stop) the session. Idempotent.
    fn close<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let guard = self.guard.clone();
        let b = self.browsers.clone();
        let id = self.session.id.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            match guard {
                Some(g) => g.close().await,
                None => b.close_session(&id).await,
            }
            .map_err(to_py)
        })
    }

    /// Keep the session running after this object goes away (no close, no warning).
    fn detach(&self) {
        if let Some(g) = &self.guard {
            g.detach();
        }
    }

    /// Fetch the current state (returns a new, non-owning Session).
    fn refresh<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let b = self.browsers.clone();
        let id = self.session.id.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let s = b.get_session(&id).await.map_err(to_py)?;
            Ok(PySession::view(b, s))
        })
    }

    #[pyo3(signature = (*, read_only=false))]
    fn live_view<'py>(&self, py: Python<'py>, read_only: bool) -> PyResult<Bound<'py, PyAny>> {
        let b = self.browsers.clone();
        let id = self.session.id.clone();
        let mode = if read_only {
            LiveViewMode::ReadOnly
        } else {
            LiveViewMode::Interactive
        };
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let url = b.live_view(&id, mode).await.map_err(to_py)?;
            Ok(url.expose_secret().to_string())
        })
    }

    fn __aenter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let obj = slf.clone().into_any().unbind();
        pyo3_async_runtimes::tokio::future_into_py(slf.py(), async move { Ok(obj) })
    }

    #[pyo3(signature = (*_args))]
    fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _args: &Bound<'py, PyTuple>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.close(py)
    }
}

impl Drop for PySession {
    fn drop(&mut self) {
        let Some(guard) = self.guard.take() else {
            return;
        };
        if Arc::strong_count(&guard) == 1 && guard.is_owned_open() {
            let msg = format!(
                "{} session {} ({}) was not closed; closing it now. Use `async with` or `await session.close()`.",
                browserharbor::NAME,
                guard.id,
                guard.provider
            );
            Python::attach(|py| {
                let category = py.get_type::<PyResourceWarning>();
                if let Ok(cmsg) = std::ffi::CString::new(msg)
                    && let Err(err) = PyErr::warn(py, category.as_any(), &cmsg, 1)
                {
                    err.write_unraisable(py, None);
                }
            });
            // The guard's Drop closes the session; hosted providers need the runtime.
            let _runtime = pyo3_async_runtimes::tokio::get_runtime().enter();
            drop(guard);
            return;
        }
        drop(guard);
    }
}

/// A stored profile.
#[pyclass(name = "Profile", module = "browserharbor_rs", frozen, get_all)]
struct PyProfile {
    provider: &'static str,
    id: String,
    name: Option<String>,
    created_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<Profile> for PyProfile {
    fn from(p: Profile) -> Self {
        Self {
            provider: p.provider.as_str(),
            id: p.id,
            name: p.name,
            created_at: p.created_at,
        }
    }
}

#[pymethods]
impl PyProfile {
    fn __repr__(&self) -> String {
        format!(
            "<Profile provider={} id={} name={:?}>",
            self.provider, self.id, self.name
        )
    }
}

/// Run the command line with `argv` (including the program name); returns the exit code.
#[pyfunction]
fn cli_main(py: Python<'_>, argv: Vec<String>) -> i32 {
    py.detach(|| browserharbor_cli::main_from_args(argv))
}

#[pymodule]
fn _browserharbor_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("BrowserHarborError", py.get_type::<BrowserHarborError>())?;
    m.add("UnsupportedError", py.get_type::<UnsupportedError>())?;
    m.add("InvalidOptionError", py.get_type::<InvalidOptionError>())?;
    m.add("ConfigError", py.get_type::<ConfigError>())?;
    m.add("AuthError", py.get_type::<AuthError>())?;
    m.add("PlanError", py.get_type::<PlanError>())?;
    m.add("RateLimitError", py.get_type::<RateLimitError>())?;
    m.add("NotFoundError", py.get_type::<NotFoundError>())?;
    m.add("ApiError", py.get_type::<ApiError>())?;
    m.add("LaunchError", py.get_type::<LaunchError>())?;
    m.add_class::<PyBrowsers>()?;
    m.add_class::<PyLaunch>()?;
    m.add_class::<PySession>()?;
    m.add_class::<PyProfile>()?;
    m.add_function(wrap_pyfunction!(open, m)?)?;
    m.add_function(wrap_pyfunction!(open_auto, m)?)?;
    m.add_function(wrap_pyfunction!(cli_main, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
