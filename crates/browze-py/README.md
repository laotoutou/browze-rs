# browze-rs (Python)

Async Python bindings for [browze](https://github.com/phil65/browze-rs): one API for
browser sessions on **Steel**, **Browserbase**, **Kernel** and a **local Chromium**. It manages
sessions only (create, CDP URL, live view, list, close, profiles); hand `session.cdp_url` to
Playwright, Puppeteer or any CDP client.

```bash
uv add browze-rs   # CPython >= 3.14, prebuilt abi3 wheels
```

```python
import asyncio

import browze_rs as bz
from playwright.async_api import async_playwright


async def main() -> None:
    browsers = bz.open("steel")  # STEEL_API_KEY from the environment; or bz.open("local")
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
- The package installs one command, `browze` (the CLI and MCP server).

See the [main README](https://github.com/phil65/browze-rs#readme) for the providers, their
capabilities and the CLI.
