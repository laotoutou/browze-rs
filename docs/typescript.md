# TypeScript / Bun / Node

[Install it](installation.md), and Playwright with `npm install playwright`.

--8<-- "README.md:typescript"

Without `await using`, call `session.close()` in a `finally` block.

## Browsers

`open(provider, options?)` takes `"steel"`, `"browserbase"`, `"kernel"` or `"local"`. `openAuto(options?)`
takes the first provider with an [API key](providers.md#api-keys) in the environment, or else the local
browser.

| Option | |
|---|---|
| `apiKey`, `baseUrl` | only for `open` |
| `projectId` | Browserbase project |
| `clientId` | value of [the label](sessions.md#cleaning-up) on every session (default `"default"`) |
| `httpTimeout` | seconds (default 30) |
| `chrome`, `engine`, `noSandbox`, `profilesDir`, `browserArgs`, `launchTimeout` | [local browser](providers.md#the-local-browser) |

| Method | |
|---|---|
| `launch(options?)` | start a session that you own |
| `createSession(options?)` | start a session that nobody closes for you |
| `validate(options?)` | check [options](sessions.md#options) without starting anything |
| `getSession(id)`, `listSessions({ all, labels, limit })` | |
| `closeSession(id)`, `reap(labels?)`, `closeAll()` | see [Cleaning up](sessions.md#cleaning-up) |
| `liveView(id, readOnly?)` | a URL to watch the browser |
| `ensureProfile(name)`, `createProfile()`, `getProfile()`, `listProfiles()`, `deleteProfile()` | [profiles](sessions.md#profiles) |
| `requestJson(method, path, body?)` | any other call to the provider's API |

`browsers.capabilities` says what the provider can do.

## Session

`id`, `provider`, `status`, `cdpUrl`, `liveViewUrl`, `createdAt`, `expiresAt`, `profileId`, `labels` and
`raw` (the provider's answer). `JSON.stringify(session)` leaves out the URLs, as they contain access
tokens; `session.toObject(true)` has them.

`await session.close()` ends it, `await session.refresh()` reads its current state, and
`session.detach()` keeps it running when the object goes away.
