from collections.abc import Generator
from datetime import datetime
from os import PathLike
from types import TracebackType
from typing import Any, Literal, NotRequired, Self, TypeAlias, TypedDict, Unpack

__version__: str

ProviderName: TypeAlias = Literal["local", "steel", "browserbase", "kernel"]

class BrowserHarborError(Exception): ...
class UnsupportedError(BrowserHarborError): ...
class InvalidOptionError(BrowserHarborError): ...
class ConfigError(BrowserHarborError): ...
class AuthError(BrowserHarborError): ...
class PlanError(BrowserHarborError): ...
class RateLimitError(BrowserHarborError): ...
class NotFoundError(BrowserHarborError): ...
class ApiError(BrowserHarborError): ...
class LaunchError(BrowserHarborError): ...

class ManagedProxy(TypedDict):
    type: Literal["managed"]
    country: NotRequired[str]
    state: NotRequired[str]
    city: NotRequired[str]

class CustomProxy(TypedDict):
    type: Literal["custom"]
    server: str
    username: NotRequired[str]
    password: NotRequired[str]

class NoProxy(TypedDict):
    type: Literal["off"]

class SessionOptions(TypedDict, total=False):
    """Options of a new session. Unset = provider default; an option the provider cannot honour
    raises `UnsupportedError` before anything is started."""

    max_duration: float | None
    """Hard maximum lifetime in seconds (default 300 where the provider has a maximum)."""
    idle_timeout: float | None
    """End the session after this many seconds without activity."""
    keep_alive: bool | None
    viewport: tuple[int, int] | None
    headless: bool | None
    region: str | None
    proxy: ManagedProxy | CustomProxy | NoProxy | None
    stealth: bool | None
    solve_captchas: bool | None
    profile: str | None
    """Profile name (providers with named profiles)."""
    profile_id: str | None
    persist_profile: bool
    """Write the session's state back to the profile (without a profile: save it as a new one
    where supported)."""
    record: bool | None
    extension_ids: list[str] | None
    labels: dict[str, str] | None
    start_url: str | None
    extra: dict[str, Any] | None
    """Provider-specific fields, merged into the request body last (not validated)."""

class Capabilities(TypedDict):
    live_view: Literal["none", "read_only", "interactive", "interactive_and_read_only"]
    recording: Literal["rrweb", "video", "both"] | None
    regions: list[str]
    list_sessions: bool
    labels: bool
    label_filter: bool
    max_duration: bool
    idle_timeout: bool
    extend: bool
    keep_alive_flag: bool
    profiles: bool
    profile_by_name: bool
    profile_create: bool
    profile_list: bool
    profile_from_session: bool
    managed_proxy_geo: bool
    custom_proxy: bool
    stealth: bool
    captcha_solving: bool
    headless_choice: bool
    viewport: bool
    extensions: bool
    start_url: bool

class Profile:
    provider: str
    id: str
    name: str | None
    created_at: datetime | None

class Session:
    """A browser session. Sessions from `Browsers.launch()` are owned: `close()`, leaving
    `async with`, or (as a fallback, with a `ResourceWarning`) garbage collection closes them."""

    @property
    def id(self) -> str: ...
    @property
    def provider(self) -> str: ...
    @property
    def status(
        self,
    ) -> Literal["starting", "running", "stopped", "failed", "timed_out"] | str: ...
    @property
    def cdp_url(self) -> str | None:
        """CDP websocket URL for Playwright / Puppeteer (contains an access token)."""
    @property
    def live_view_url(self) -> str | None: ...
    @property
    def created_at(self) -> datetime | None: ...
    @property
    def expires_at(self) -> datetime | None: ...
    @property
    def profile_id(self) -> str | None: ...
    @property
    def labels(self) -> dict[str, str]: ...
    @property
    def raw(self) -> dict[str, Any]: ...
    @property
    def owned(self) -> bool: ...
    @property
    def closed(self) -> bool: ...
    def to_dict(self, *, reveal: bool = False) -> dict[str, Any]: ...
    async def close(self) -> None: ...
    def detach(self) -> None:
        """Keep the session running after this object goes away."""
    async def refresh(self) -> Session: ...
    async def live_view(self, *, read_only: bool = False) -> str: ...
    async def __aenter__(self) -> Self: ...
    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
    ) -> None: ...

class Launch:
    """Returned by `Browsers.launch()`: await it, or use it with `async with`."""

    def __await__(self) -> Generator[Any, None, Session]: ...
    async def __aenter__(self) -> Session: ...
    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        tb: TracebackType | None,
    ) -> None: ...

class Browsers:
    @property
    def provider(self) -> ProviderName: ...
    @property
    def client_id(self) -> str: ...
    @property
    def capabilities(self) -> Capabilities: ...
    def validate(self, **options: Unpack[SessionOptions]) -> None: ...
    def launch(self, **options: Unpack[SessionOptions]) -> Launch: ...
    async def create_session(self, **options: Unpack[SessionOptions]) -> Session:
        """Start a session without ownership (not closed when the object goes away)."""
    async def get_session(self, id: str) -> Session: ...
    async def list_sessions(
        self,
        *,
        all: bool = False,
        labels: dict[str, str] | None = None,
        limit: int | None = None,
    ) -> list[Session]: ...
    async def close_session(self, id: str) -> None: ...
    async def close_all(self) -> list[str]: ...
    async def reap(self, labels: dict[str, str] | None = None) -> list[str]: ...
    async def live_view(self, id: str, *, read_only: bool = False) -> str: ...
    async def create_profile(self, name: str | None = None) -> Profile: ...
    async def get_profile(
        self, *, id: str | None = None, name: str | None = None
    ) -> Profile: ...
    async def list_profiles(self) -> list[Profile]: ...
    async def delete_profile(
        self, *, id: str | None = None, name: str | None = None
    ) -> None: ...
    async def ensure_profile(self, name: str) -> Profile: ...
    async def request_json(self, method: str, path: str, body: Any = None) -> Any: ...

def open(
    provider: ProviderName,
    *,
    api_key: str | None = None,
    base_url: str | None = None,
    project_id: str | None = None,
    http_timeout: float | None = None,
    client_id: str | None = None,
    chrome: str | PathLike[str] | None = None,
    engine: Literal["chromium", "lightpanda"] | None = None,
    no_sandbox: bool = False,
    profiles_dir: str | PathLike[str] | None = None,
    browser_args: list[str] | None = None,
    launch_timeout: float | None = None,
) -> Browsers: ...
def open_auto(
    *,
    project_id: str | None = None,
    http_timeout: float | None = None,
    client_id: str | None = None,
    chrome: str | PathLike[str] | None = None,
    engine: Literal["chromium", "lightpanda"] | None = None,
    no_sandbox: bool = False,
    profiles_dir: str | PathLike[str] | None = None,
    browser_args: list[str] | None = None,
    launch_timeout: float | None = None,
) -> Browsers: ...
def cli_main(argv: list[str]) -> int: ...
