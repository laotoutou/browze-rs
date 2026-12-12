# browserharbor-rs (Python)

Async Python bindings for [browserharbor](https://github.com/phil65/browserharbor): one API for
browser sessions on **Steel**, **Browserbase**, **Kernel** and a **local Chromium**. It manages
sessions only (create, CDP URL, live view, list, close, profiles); hand `session.cdp_url` to
Playwright, Puppeteer or any CDP client.

```bash
uv add browserharbor-rs   # CPython >= 3.14, prebuilt abi3 wheels
```

```python
import asyncio

import browserharbor_rs as bh
from playwright.async_api import async_playwright


async def main() -> None:
    browsers = bh.open("steel")  # STEEL_API_KEY from the environment; or bh.open("local")
    async with browsers.launch(max_duration=300, viewport=(1280, 720)) as session:
        async with async_playwright() as pw:
            browser = await pw.chromium.connect_over_cdp(session.cdp_url)
            page = browser.contexts[0].pages[0] if browser.contexts else await browser.new_page()
            await page.goto("https://example.com")
            print(await page.title())
    # leaving `async with` closed the session


asyncio.run(main())
```

- An option the provider cannot honour raises `UnsupportedError` before anything is started.
- A session that is garbage-collected while open emits a `ResourceWarning` and is closed.
  `session.detach()` keeps it running on purpose.
- A local browser never outlives the Python process, however it exits.
- The package installs one command, `browserharbor` (the CLI and MCP server).

See the [main README](https://github.com/phil65/browserharbor#readme) for the providers, their
capabilities and the CLI.
