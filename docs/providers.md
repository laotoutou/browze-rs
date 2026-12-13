# Providers

--8<-- "README.md:providers"

## API keys

| Provider | Environment variable |
|---|---|
| Steel | `STEEL_API_KEY` |
| Browserbase | `BROWSERBASE_API_KEY`, and if you like `BROWSERBASE_PROJECT_ID` |
| Kernel | `KERNEL_API_KEY` |

This is also the order in which `open_auto()` and the command line look for them. A key can be passed
explicitly, too. The variables are only used with the provider's own address: with a custom base URL, pass the
key if that server wants one.

## The local browser

The browser is the one you name (`chrome`, `--chrome`), or `CHROME_PATH`, or else the first Chrome,
Chromium, Edge or Brave on the `PATH` or in the usual places. It is headless unless you say `headless=False`,
and starts with an empty profile in a temporary folder.

| Python | Command line | |
|---|---|---|
| `chrome` | `--chrome` | the executable |
| `engine` | `--engine` | `chromium` (default) or `lightpanda`, which has no profiles, proxy, viewport or start URL |
| `no_sandbox` | `--no-sandbox` | needed as root in a container |
| `profiles_dir` | `--profiles-dir` | where named profiles are kept |
| `browser_args` | | more arguments for the browser |
| `launch_timeout` | | seconds to wait for it (default 20) |

- It runs until it is closed or your process ends, or until `max_duration` if you set one.
- Only the process that started it can list and close it.
- On Windows it can stay behind when your process is killed; Linux and macOS stop it then, too.

Named profiles are in `browze/profiles` in your data folder (`~/.local/share` on Linux, `~/Library/Application
Support` on macOS, `%LOCALAPPDATA%` on Windows). One session at a time can use a profile with
`persist_profile`.
