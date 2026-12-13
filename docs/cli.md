# Command line

--8<-- "README.md:cli"

`browze session new --help` lists the flags for [the session options](sessions.md#options). The MCP
server has [its own page](mcp.md).

## Options of every command

| Option | |
|---|---|
| `-p`, `--provider NAME` | `steel`, `browserbase`, `kernel` or `local`; default: the first with an [API key](providers.md#api-keys) in the environment, or else `local` |
| `--api-key KEY` | instead of the environment variable |
| `--base-url URL` | a self-hosted Steel |
| `--project-id ID` | Browserbase project |
| `--client-id ID` | value of [the label](sessions.md#cleaning-up) on every session (default `default`) |
| `--chrome PATH`, `--engine NAME`, `--no-sandbox`, `--profiles-dir DIR` | [local browser](providers.md#the-local-browser) |
| `--http-timeout SECS` | default 30 |
| `--json` | print JSON; errors too, on stderr: `{"error": {"kind": ..., "message": ...}}` |

`--api-key` and `--base-url` need `--provider`. The exit code is 1 after an error, 2 for wrong arguments.
