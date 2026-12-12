"""Async Python bindings for browze: hosted browser sessions (Steel, Browserbase, Kernel)
and a local Chromium behind one API. Hand `session.cdp_url` to Playwright, Puppeteer or any CDP
client."""

from browze_rs._browze_rs import (
    ApiError,
    AuthError,
    BrowzeError,
    Browsers,
    ConfigError,
    InvalidOptionError,
    Launch,
    LaunchError,
    NotFoundError,
    PlanError,
    Profile,
    RateLimitError,
    Session,
    UnsupportedError,
    __version__,
    open,
    open_auto,
)

__all__ = [
    "ApiError",
    "AuthError",
    "BrowzeError",
    "Browsers",
    "ConfigError",
    "InvalidOptionError",
    "Launch",
    "LaunchError",
    "NotFoundError",
    "PlanError",
    "Profile",
    "RateLimitError",
    "Session",
    "UnsupportedError",
    "__version__",
    "open",
    "open_auto",
]
