# Rust

[Install it](installation.md). The example also needs `chromiumoxide`, `futures` and `tokio`.

--8<-- "README.md:rust"

Dropping a `SessionGuard` closes the session in the background, which needs a running Tokio runtime;
`detach()` keeps it running.

| Feature | |
|---|---|
| `local`, `steel`, `browserbase`, `kernel` | the providers, all on by default |
| `schema` | `schemars::JsonSchema` for the models |

Another provider can be added from outside: implement `BrowserProvider` and pass it to
`Browsers::from_provider`.

The full API reference is [here](https://phil65.github.io/browze-rs/rust/browze/).
