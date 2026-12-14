# Rust

[Install it](installation.md). The example also needs `chromiumoxide`, `futures` and `tokio`.

--8<-- "README.md:rust"

Dropping a `SessionGuard` closes the session in the background, which needs a running Tokio runtime;
`detach()` keeps it running.

| Feature | |
|---|---|
| `local`, `steel`, `browserbase`, `kernel` | the providers, all on by default |
| `schema` | `schemars::JsonSchema` for the models |

An external provider implements `BrowserProvider`, returns `ProviderKind::External`
from `kind()`, and registers with `Browsers::from_provider`. Start with
`Capabilities::default()`, then enable only the features the adapter implements.
Construct the result with `Session::new(ProviderKind::External, id, status)` and
keep any CDP credential in the session's `SecretString`.

If the remote API provisions browsers asynchronously, as in the
[Cloudbrowser REST API](https://cloudbrowser.tv/docs/api), wait for the create
operation to finish before returning a usable session. The adapter owns
cleanup of resources it creates. Registering a Rust provider does not add it
to the built-in CLI provider list.

The full API reference is [here](https://phil65.github.io/browze-rs/rust/browze/).
