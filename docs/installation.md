# Installation

There is no release yet: install from source. This needs [Rust](https://rustup.rs) 1.95 or newer.

=== "Python"

    ```bash
    pip install "browze-rs @ git+https://github.com/phil65/browze-rs#subdirectory=crates/browze-py"
    ```

    CPython 3.14 or newer. This also installs the `browze` command.

=== "TypeScript / Bun"

    ```bash
    git clone https://github.com/phil65/browze-rs
    cd browze-rs/crates/browze-napi
    bun install && bun run build:release
    ```

    Then, in your project:

    ```bash
    npm install /path/to/browze-rs/crates/browze-napi   # or: bun add
    ```

=== "Command line & MCP"

    ```bash
    cargo install --git https://github.com/phil65/browze-rs browze-cli
    ```

=== "Rust"

    ```bash
    cargo add browze --git https://github.com/phil65/browze-rs
    ```

The hosted providers need an [API key](providers.md#api-keys); the local one a Chrome, Chromium, Edge or
Brave on this machine.
