# `browserharbor`

One async API for browser sessions on hosted providers (**Steel**, **Browserbase**, **Kernel**)
and a **local Chromium**, for agents. Native bindings for **Python** (`pyo3`, async-only) and
**TypeScript / Bun / Node** (`napi-rs`), plus a single-binary **CLI & MCP server**.

It does session management only: create a session with options, get its CDP websocket URL and
live-view URL, keep it alive, list it, close it, reuse persistent profiles, and check what a
provider can do. Automation stays with Playwright, Puppeteer or chromiumoxide, which connect to
the CDP URL.

> Working name. See [PLAN.md](PLAN.md) for the roadmap and [SPEC.md](SPEC.md) for the API and
> each provider's field mapping.

## Highlights

- **One shared core** for Rust (`browserharbor`), Python and TypeScript (`browserharbor-rs`) and
  the CLI / MCP server (`browserharbor-cli`).
- **Thin `reqwest` (`rustls`) + `serde` clients**, no vendor SDKs; each provider behind its own
  Cargo feature.
- **Options are never dropped silently.** An option a provider cannot honour fails with
  `Unsupported` before any request that could start a billable browser; `extra` passes
  provider-specific JSON fields through.
- **Leaked sessions cost money**, so: a short default lifetime (5 min where the provider has a
  maximum), `async with` / `await using` / an owning `SessionGuard`, a warning and a fallback close
  when an open session object is dropped, a label on every session and `reap()` / `close_all()`.
- **A local browser never outlives its owner**: it stops with its session object, its provider,
  and on any process exit (a watchdog kills its process group, even after SIGKILL).
- **Tokens stay out of logs**: CDP and live-view URLs are redacted in `Debug`, `repr`, default JSON
  and listings.
- **Credentials** from `STEEL_API_KEY`, `BROWSERBASE_API_KEY` (+ optional
  `BROWSERBASE_PROJECT_ID`), `KERNEL_API_KEY`, or passed explicitly. Environment keys are never sent
  to a custom `base_url`.

## Installation

- **Python** (CPython >= 3.14, prebuilt `abi3` wheels): `uv add browserharbor-rs`. Installs one
  command: `browserharbor`.
- **TypeScript / Bun / Node**: `bun add browserharbor-rs` (or `npm install browserharbor-rs`).
- **CLI & MCP server**: a binary from GitHub Releases, or `cargo install browserharbor-cli`.
- **Rust**:
  ```toml
  [dependencies]
  browserharbor = "0.1" # features: local, steel, browserbase, kernel (default), schema
  ```

## Workspace layout

| Crate | Purpose |
|---|---|
| `crates/browserharbor` | Core async library: models, the `BrowserProvider` trait, providers (`local`, `steel`, `browserbase`, `kernel` features) |
| `crates/browserharbor-cli` | `browserharbor` CLI (`--json`) + stdio MCP server (`browserharbor mcp`, `rmcp`) |
| `crates/browserharbor-py` | Async-only PyO3 bindings (`browserharbor_rs` + `.pyi` stubs) |
| `crates/browserharbor-napi` | `napi-rs` bindings for Bun / Node with generated `index.d.ts` |

## Quickstart: hand the CDP URL to your automation library

### Python + Playwright

```python
import asyncio

import browserharbor_rs as bh
from playwright.async_api import async_playwright


async def main() -> None:
    browsers = bh.open("steel")  # or "browserbase", "kernel", "local", or bh.open_auto()
    async with browsers.launch(max_duration=300, viewport=(1280, 720)) as session:
        async with async_playwright() as pw:
            browser = await pw.chromium.connect_over_cdp(session.cdp_url)
            page = browser.contexts[0].pages[0] if browser.contexts else await browser.new_page()
            await page.goto("https://example.com")
            print(await page.title())
    # leaving `async with` closed the session


asyncio.run(main())
```

### TypeScript + Playwright (Bun / Node)

```ts
import { open } from "browserharbor-rs";
import { chromium } from "playwright";

const browsers = open("kernel");
{
  await using session = await browsers.launch({ idleTimeout: 120, viewport: { width: 1280, height: 720 } });
  const browser = await chromium.connectOverCDP(session.cdpUrl!);
  const page = browser.contexts()[0]?.pages()[0] ?? (await browser.newPage());
  await page.goto("https://example.com");
  console.log(await page.title(), "watch it live:", await session.liveView());
} // `await using` closed the session here
```

### Rust + chromiumoxide

```rust
use browserharbor::{Browsers, ClientOptions, ProviderKind, SessionOptions, Viewport};
use chromiumoxide::Browser;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let browsers = Browsers::open(ProviderKind::Local, ClientOptions::default())?;
    let session = browsers
        .launch(&SessionOptions::default().with_viewport(Viewport::new(1280, 720)))
        .await?;

    let (browser, mut handler) = Browser::connect(session.cdp_url().unwrap()).await?;
    let events = tokio::spawn(async move { while handler.next().await.is_some() {} });
    let page = browser.new_page("https://example.com").await?;
    println!("{:?}", page.get_title().await?);

    drop(browser);
    events.abort();
    session.close().await?; // dropping the guard would close it too (with a warning)
    Ok(())
}
```

### CLI & MCP server

```bash
browserharbor providers                      # compiled in / configured
browserharbor -p steel capabilities
browserharbor -p steel session new --max-duration 600 --viewport 1280x720 --label job=crawl
browserharbor -p local session new           # holds the local browser until Ctrl-C
browserharbor -p kernel session new --wait   # closes it on Ctrl-C / SIGTERM
browserharbor -p steel session list [--all] [--label k=v] [--reveal]
browserharbor -p steel session live-view <id> [--read-only]
browserharbor -p steel session close <id>
browserharbor -p steel session close-all     # this client's sessions (label browserharbor=default)
browserharbor -p steel session close-all --all --dry-run   # every active session of the account
browserharbor -p kernel profile ensure work
browserharbor -p steel mcp                   # stdio MCP server
browserharbor completions zsh > _browserharbor
```

`--json` prints JSON; `session new` always prints the CDP URL (that is its purpose), `get` and
`list` redact the URLs unless `--reveal`. The MCP server has the tools `capabilities`,
`create_session`, `get_session`, `list_sessions`, `close_session`, `close_all_sessions`,
`live_view_url`, `list_profiles` and `ensure_profile`; sessions it created are closed when it stops
unless created with `keep: true`.

## Providers and capabilities

| Capability | local | steel | browserbase | kernel |
|---|---|---|---|---|
| `max_duration` (hard lifetime) | yes (timer) | yes | yes (60 s to 6 h) | no |
| `idle_timeout` | no | yes | no | yes (10 s to 72 h) |
| `keep_alive_flag` (needs a flag to survive a disconnect) | no | no | yes | no |
| `live_view` | none | interactive and read-only | interactive | interactive and read-only |
| `labels` / server-side `label_filter` | yes / no | yes / yes | yes / yes | yes / yes |
| `profiles` | yes (user-data-dirs) | yes | yes (contexts) | yes |
| `profile_by_name` | yes | no | no | yes |
| `profile_create` / `profile_list` | yes / yes | no / yes | yes / no | yes / yes |
| `profile_from_session` (persist a new profile) | no | yes | no | no |
| `managed_proxy_geo` / `custom_proxy` | no / yes (no credentials) | yes / yes | yes / yes | no / no |
| `stealth` | no | no | yes (`verified`) | yes |
| `captcha_solving` | no | yes | yes | yes |
| `headless_choice` | yes (default headless) | yes | no | yes |
| `viewport` | yes | yes | yes | yes |
| `extensions` | no | yes | yes (one) | yes |
| `start_url` | yes | no | no | yes |
| `recording` | no | rrweb + video | video | video |
| `regions` | none | 8 | 4 | 4 |

Plan limits are not modelled: a feature the account's plan lacks fails with `Plan` (402 / 403).
The local provider launches a Chromium-family browser (`--remote-debugging-port=0`; binary from
`--chrome`, `CHROME_PATH` or the usual install paths) or, with `engine = lightpanda`,
`lightpanda serve`. Steel's open-source `steel-browser` (Docker) works through `--base-url`.

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features          # needs Chrome for the local tests (else skipped)

# Self-hosted Steel integration test
docker run -d --rm -p 3000:3000 -p 9223:9223 ghcr.io/steel-dev/steel-browser
STEEL_SELF_HOSTED_URL=http://localhost:3000 cargo test -p browserharbor --test steel_self_hosted

# Python bindings
cd crates/browserharbor-py && uv sync && uv run pytest -q

# TypeScript / Bun bindings
cd crates/browserharbor-napi && bun install && bun run build && bun run typecheck && bun test
```
