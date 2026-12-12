# Changelog

## Unreleased (0.1.0)

- Core: `Browsers` / `SessionGuard` / `BrowserProvider` with the `local` (Chromium, Lightpanda),
  `steel` (cloud and self-hosted), `browserbase` and `kernel` providers; session options validated
  against static capabilities before any request; redacted CDP / live-view URLs; labels, `reap`,
  `close_all`; profiles.
- CLI and stdio MCP server (`browserharbor`).
- Python bindings (`browserharbor-rs` on PyPI, `async with`) and TypeScript / Bun / Node bindings
  (`browserharbor-rs` on npm, `await using`).
