# Python

[Install it](installation.md), and Playwright with `pip install playwright`. No `playwright install` is
needed, as browze provides the browser.

--8<-- "README.md:python"

## Browsers

`open(provider)` takes `"steel"`, `"browserbase"`, `"kernel"` or `"local"`. `open_auto()` takes the first
provider with an [API key](providers.md#api-keys) in the environment, or else the local browser.

| Argument | |
|---|---|
| `api_key`, `base_url` | not for `open_auto()` |
| `project_id` | Browserbase project |
| `client_id` | value of [the label](sessions.md#cleaning-up) on every session (default `"default"`) |
| `http_timeout` | seconds (default 30) |
| `chrome`, `engine`, `no_sandbox`, `profiles_dir`, `browser_args`, `launch_timeout` | [local browser](providers.md#the-local-browser) |

| Method | |
|---|---|
| `launch(**options)` | start a session that you own; use it with `async with`, or `await` it and call `close()` |
| `create_session(**options)` | start a session that nobody closes for you |
| `validate(**options)` | check [options](sessions.md#options) without starting anything |
| `get_session(id)`, `list_sessions(all=False, labels=None, limit=None)` | |
| `close_session(id)`, `reap(labels=None)`, `close_all()` | see [Cleaning up](sessions.md#cleaning-up) |
| `live_view(id, read_only=False)` | a URL to watch the browser |
| `ensure_profile(name)`, `create_profile()`, `get_profile()`, `list_profiles()`, `delete_profile()` | [profiles](sessions.md#profiles) |
| `request_json(method, path, body=None)` | any other call to the provider's API |

`browsers.capabilities` says what the provider can do.

## Session

`id`, `provider`, `status`, `cdp_url`, `live_view_url`, `created_at`, `expires_at`, `profile_id`, `labels`
and `raw` (the provider's answer). `to_dict()` leaves out the URLs, as they contain access tokens;
`to_dict(reveal=True)` has them.

`await session.close()` ends it, `await session.refresh()` reads its current state, and
`session.detach()` keeps it running when the object goes away.
