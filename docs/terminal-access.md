# Terminal access: the wire contract

`losos`, the terminal client in `admin-ui/tui/`, manages a box (and, for the
operator, an edge) without SSH.

A **box** signs the terminal in with LosOS Login, the same device-code flow
the companion uses (`losos-tui`, below). Calls then go out as
`Authorization: Bearer`, and lososd treats that token as the person who
approved it, so their role and sections apply as they do in the admin pages.
The signed envelope further down is what an **edge** still uses, and what
lososd still accepts for a seeded key. A box's terminal no longer sends one.

This page is the contract between the client, `lososd`
(`backend/src/access.rs`, `backend/src/http/access/`) and the shared Rust crate
both servers use (`backend/access/`, `losos-access`).

## Two credentials, both needed

- **A personal access token.** Made and revoked in the web UI
  (Settings, Access tokens). The web UI shows it once. The box keeps only
  its SHA-256. A token carries its owner, the person who was signed in when
  it was made, and every call with it runs as that person.
- **A GPG key that was seeded before the box ran.** The public half is
  `losos.access.gpgKeys`, written into the box's `install-target.nix` by the
  installer (`losos-ctl install --gpg-key FILE`, or the ISO's own
  `losos.access.gpgKeys`). Nothing at runtime adds one: the web UI shows the
  seeded keys and cannot change them, the Advanced pane treats the option as
  fixed by the installer, and `POST /api/apply` refuses it.

Every token is bound to one seeded key. A request is honoured only when it
carries a live token **and** is signed by the key that token is bound to.
Someone who steals a web session can make a token, but cannot use it
without the owner's secret key; someone who steals the secret key has
nothing to use it with until they also have a token.

## Tokens

```
losos_pat_<id: 8 hex>_<secret: 40 hex>
```

The box stores `{id, name, fingerprint, scope, created, expires, lastUsed,
sha256, owner}` in `/var/lib/losos/access/tokens.json` (mode 0600, under `/var`, so
it is kept across the nightly reboot). `scope` is `read` (GET only) or `full`.
`expires` is a Unix time or `null`. At most 32 tokens.

## Keys

Each box generates an OpenPGP key on first start
(`/var/lib/losos/access/host-key.asc`, mode 0600): an Ed25519 signing
primary key and two decryption subkeys, Curve25519 and ML-KEM-768+X25519
(RFC 9980). A client that supports ML-KEM-768+X25519 seals every call to
that subkey alone, because adding a Curve25519 copy of the session key
would let a future quantum computer decrypt traffic recorded today. Older
clients (GnuPG 2.4, OpenPGP.js 6) skip the hybrid subkey and seal to
Curve25519 instead.

Keys created before the hybrid subkey existed add it on the next start
under the same fingerprint. Replies follow the same rule, sealing to the
client's ML-KEM-768+X25519 subkey when available. The terminal client does
not need a GPG key for the box (`losos login` only probes the address and
pins the TLS certificate), while an edge device still uses its GPG host
key. The public half is served without authentication for sealed-envelope
callers, similar to SSH host key pinning:

```
GET /api/access/host-key
200 {"fingerprint": "<40 hex, upper case>", "publicKey": "-----BEGIN PGP PUBLIC KEY BLOCK-----…", "edgeUrl": "https://<name>.<edge zone>" | null}
```

`edgeUrl` is where the client reaches the box away from its LAN (below),
and `null` when the box has no edge or keeps the terminal on its LAN.

The client's key must be able to sign and must have an encryption subkey,
which every key `gpg --full-generate-key` makes does.

## One call

```
POST /api/access/call
Content-Type: application/pgp-encrypted
<an ASCII-armoured OpenPGP message, signed by the client key, encrypted to the host key>
```

The message's literal data is UTF-8 JSON:

```json
{
  "v": 1,
  "host": "<host key fingerprint>",
  "token": "losos_pat_…",
  "method": "GET",
  "path": "/api/graphql?query=%7B+boxState+%7B+mode+%7D+%7D",
  "ts": 1760000000,
  "nonce": "<32 hex>",
  "body": null
}
```

Inside an envelope, a box is asked at `/api/graphql`, its GraphQL API (`backend/graphql/`). A
question that only reads goes as a GET with `query` and `variables` in the
query string, because a `read` token may make no other call, and GET runs no
mutation. A mutation is a POST with `{"query", "variables"}` as the `body`.
The answer is `{"data", "errors"?}`; an error carries the refusal's sentence,
and in `extensions` the status and flags the box gave. An edge has no such
API and is called at its own paths (docs/edge-terminal.md).

The server, in this order:

1. decrypts with the host key (400 if it is not a message for this host);
2. checks the signature against the seeded keys (401 if none made it);
3. checks `host` is its own fingerprint (400), `ts` is within 300 s of its
   clock (401), and `nonce` has not been seen in the last 600 s (409);
4. checks the token: known, not expired, bound to the key that signed, and
   its scope allows `method` (401, or 403 for scope);
5. checks the path: it starts with `/api/`, has no `..`, and is not under
   `/api/access` or `/api/setup` (403). A token can never make, list or
   revoke tokens;
6. runs the request against its own loopback API as the web UI would, with
   the admin token and, for a token with an owner, `X-Losos-As: <name>`, and
   seals the answer. lososd honours `X-Losos-As` only together with the
   admin token, and it makes the call run as that person, so their sections
   (`backend/sections.json`) apply as they do in the browser. A token with
   no owner, made before tokens carried one or made with the spare key, acts
   as an administrator. A token whose owner is no longer on the box gets
   401. A `body` that is a JSON string goes as raw `text/plain`, which is
   how a route that takes text gets it; any other body goes as JSON.

Failures in steps 1 to 5 answer plain JSON, `{"error": "…"}`, with the
status above, because the server cannot yet encrypt to anyone it trusts.
Each one counts against the per-address throttle the Bearer routes use.

A sealed answer has the status of the inner call and
`Content-Type: application/pgp-encrypted`. It is signed by the host key and
encrypted to the client key that signed the request. Its literal data:

```json
{ "v": 1, "nonce": "<the request's nonce>", "status": 200, "body": { … } }
```

The client checks the signature against the pinned host key and that
`nonce` is the one it sent, so an answer cannot be replayed onto another
request. `body` is the inner answer's JSON, or a string when it was not
JSON.

## The web UI's side

All three are in the `access` section: an administrator, a person in
`losos-access`, or the spare key. A person who is not an administrator sees
and revokes only their own tokens (revoking someone else's answers 404); a
new token's owner is the person who made it, and none for the spare key.

```
GET  /api/access
200 {"hostKey": {"fingerprint"}, "keys": [{"fingerprint", "userIds", "created"}],
     "tokens": [{"id", "name", "fingerprint", "scope", "created", "expires", "lastUsed", "owner"?}]}

POST /api/access/tokens   {"name", "fingerprint", "scope": "read"|"full", "expiresInDays": 30|90|365|null}
200 {"token": "losos_pat_…", "record": {…}}
400 {"error"}             a name that is empty or over 64 characters, a key that was not seeded, a bad scope
409 {"error"}             32 tokens already

POST /api/access/tokens/revoke   {"id"}
200 {"revoked": true}
404 {"error"}
```

## What the client keeps, and where

Nothing in a plain file. `losos` stores everything in the desktop's Secret
Service through libsecret (`secret-tool`), so GNOME Keyring, KWallet and
KeePassXC all work. Every item carries `service=losos` and a `kind`:

| kind | other attributes | secret |
|---|---|---|
| `gpg-key` | `fingerprint` | the armoured secret key, as exported (still under its passphrase if it had one) |
| `host` | `url` | JSON: `{"url", "kind": "box"\|"edge", "fingerprint", "publicKey", "token", "keyFingerprint", "tlsPin"?, "edgeUrl"?, "accessToken"?, "refreshToken"?, "expiresAt"?}`. A box signed in with LosOS Login fills the last three and leaves `token` empty. A record whose `token` is still `losos_pat_…` is the old sign-in: the client refuses it and says to run `losos login` again. |
| `cloud` | `url` | JSON: `{"url", "user", "secret", "location"}`, the LosOS Cloud app password of `losos cloud setup` |
| `git` | `url`, `protocol`, `server` | the same, with the LosOS Repos token of `losos repos setup`; `server` is the host as git's credential protocol names it |
| `companion` | `url` | JSON: `{"url", "tlsPin"?, "accessToken", "expiresAt", "refreshToken"}`, the AI agent companion's LosOS Login sign-in (below) |

`losos cloud setup` also stores the app password under GVfs's own schema,
so the file manager finds it before it would ask: `xdg:schema`
`org.gnome.keyring.NetworkPassword`, `user`, `server`, `protocol` `http`,
`object` the realm of the WebDAV challenge, `authtype` `basic`, and `port`
with the scheme's default filled in (GVfs looks up 443 for a `davs://`
address without one).

When no Secret Service answers, `losos` says so and stores nothing.

## Through the edge

All of `/api/` is LAN-only (`lanOnly`, modules/containers.nix), except
these two routes while `losos.access.throughEdge` (on by default) and
`losos.proxy.enable` are both set: `= /api/access/host-key` and
`= /api/access/call` take the tunnel's connections too, and Tor's and
I2P's, which also arrive on loopback. Nothing else changes for them: the
envelope is checked as it is on the LAN, and an edge in the middle sees
only the armoured message. lososd names the address, `https://` and
`losos.proxy.hostname`, as `edgeUrl` (`LOSOS_ACCESS_EDGE_URL`), and the
client keeps it in the host record (`edgeUrl`, above) at `login`.

The client tries the box's own URL first. Only when that one cannot be
connected to at all (the name does not resolve, or nothing takes the
connection: `HttpError::NoConnection`) does it seal the call again, with a
new nonce, and send it to `edgeUrl`, taking only a certificate the web
trusts there. A timeout or a changed certificate may have reached the box,
so neither is retried. Every call through the tunnel comes from 127.0.0.1
as far as lososd can tell, so they share one throttle.

The companion (`losos mcp`) and `losos cloud`/`git setup` reach the box's
API directly and stay on its LAN.

## The TLS certificate

A box answers HTTPS with its own self-signed certificate, which no public
authority has signed. The envelope already protects every call, but the
client still checks the transport. At `losos login` it accepts the
certificate it is shown, and when no public authority has signed it, keeps
its SHA-256 (of the DER) as `tlsPin` in the host record. Every later call
accepts that exact certificate or one the web trusts, and nothing else. A
different certificate stops the call with a warning, and `losos login` again
pins the new one once the owner has checked it. An edge with a public
certificate gets no pin.

## A box: LosOS Login

`losos login <url>` on a box does not ask for a GPG key or an access token.
It signs in with OAuth 2.0 device authorization (RFC 8628) as the public
client `losos-tui` (`modules/identity.nix`), the same flow as the companion:

1. When the box's certificate is its own, the client shows its SHA-256 and
   keeps it (`tlsPin`) once the person agrees. A script passes it as
   `--fingerprint`. A later, different certificate is refused.
2. `POST /auth/api/oidc/device-authorization` returns a link and a code. The
   person opens the link, signs in to LosOS Login (password, and the second
   factor of a person in `losos-two-factor`; `losos-locked` is denied) and
   approves **LosOS terminal**.
3. The client polls `POST /auth/api/oidc/token` and stores the access token
   (an hour) and the refresh token (30 days, rotated on every refresh) in
   the host record. Nothing else keeps them.
4. Each call is `Authorization: Bearer <access token>` to `/api/graphql` at
   the box's own URL, over that certificate. nginx lets the Bearer header through, and lososd
   introspects it (`backend/src/companion.rs`). A live token issued to
   `losos-tui` is the person it names, as `Principal::Person`, so
   `backend/sections.json` applies: an administrator, a member's sections, a
   guest, a muted person and a person blocked by a rule are all the same as in
   the admin pages. `whoami` is how the client learns the name, the
   role and which panes to show.
5. An access token within a minute of `expiresAt`, or a 401, is refreshed
   once under a lock file, after reading the keychain again. A failed
   refresh ends the sign-in. `losos logout` revokes both tokens at
   `/auth/api/oidc/revocation` and deletes the host record.

Calls stay on the box's own network. They are not sent through the edge:
the edge would see the token. An old host record that still holds
`losos_pat_…` and no LosOS Login tokens is refused with a migration
message. `losos logout` deletes it. `losos login` replaces it.

### The LosOS app

The app on Linux (`admin-ui/app/src-tauri`) runs `losos` for the person. It
takes a `losos` that answers `losos auth --help`, or copies the one
in its AppImage to `~/.local/bin` (`losos::app::Program`). It does not run it
from inside the AppImage: that is unmounted when the app closes, and git, the
AI tools and the syncing service start `losos` later by its path. The app
reads what `losos` does from `--json`: one object per line, `event` naming it
(`admin-ui/tui/src/commands/event.rs`).

1. `losos auth status --json`, and without a sign-in `losos auth login
   --json`. The `approve` event's link opens in the app's window, only when
   it is on the box itself.
2. `losos auth token --json` gives the app the access token. It stays in the
   app's Rust side; no page, the app's own included, is given it.
3. `POST /auth/api/oidc/session` with that token as the Bearer answers
   `Set-Cookie: losos_session=…`, which the app puts in its web view. The
   window skips this when it already has a session.

That route (`backend/src/signon/oauth/handoff.rs`) takes a live access token
issued at the same host to a client marked `web_session` in the clients file,
which is `losos-tui` alone. The session starts at the level of the session
that approved the token, so a second step passed there is not asked for again,
and it lasts as long as **Remember me** does. It is a session of its own: `losos logout` does not end it, signing out in
the window does. Each one is in the audit log as `token-signed-in`. A box
without the route answers 404 and LosOS Login asks in the window instead.

The box's pages see `window.__LOSOS_APP__` in the app and may link to
`/losos-app/setup`, which the app opens as its setup page
(`bridge.rs`). Nothing runs until the person presses the button there.

The window has no title bar. The app's user agent ends in `LosOSApp/<version>
(page)`, or `(system)` on macOS, whose own buttons stay. nginx answers it with
the cookie `losos_app` (`modules/app-window.nix`), which makes the web UI keep
places for the app (`src/components/app-slots.tsx`): the window's buttons in
the top right corner, macOS's own over the sidebar, the app's actions on the
Overview and the state of syncing in Settings › Your account. `frame.js` fills only
those. A page without them gets the buttons in the same corner.

On Linux the desktop's settings decide this
(`src-tauri/src/titlebar/desktop.rs`). GTK's `gtk-decoration-layout` gives the
buttons, their order and their side, so the user agent can also say `(left)`,
`(both)` or `(none)`, and the icon theme draws them. On Wayland `compositor.rs`
first asks for client-side decorations with a window that is never shown. A
compositor that answers `server_side`, as LosOS Desktop, sway and dwl do, keeps
the buttons, and the page shows none. The user agent and the cookie change the
layout and give no access.

On macOS the app's actions are in the menu bar (`src-tauri/src/menu/`)
instead. The page sends it the sidebar's entries and the actions the open app
lists in the command palette (`src/lib/app-menus.ts`); `given.rs` keeps only
paths on the box and caps their number. A choice goes back to the page by name.

The page is drawn at the system's text size times the person's zoom
(`window/scale.rs`). WebKitGTK, WebView2 and Android's web view draw the text
size by themselves, so there the app sets only the window's size and the
person's zoom. An iPhone's web view ignores a zoom, so `frame.js` measures the
body text there and sets `-webkit-text-size-adjust`, up to twice the usual
size. On macOS 26 and later the window has an `NSGlassEffectView` under a
see-through sidebar, and `window/glass.rs` passes the page the value of the slider,
which macOS keeps in the undocumented `NSGlassTintAmount`.

### Syncing

`losos sync` (`admin-ui/tui/src/sync/`) compares the folder, LosOS Cloud over
WebDAV and what both were after the last pass, and carries the difference out
with `If-Match`, so a file changed meanwhile is never overwritten. The record
is in the client's state folder. It also names whose files a folder has
(`sync/owner.rs`): another account of the box syncs beside it, in
`LosOS (<login>)`. `sync background on` registers a systemd user
unit, a launch agent or a value of the Windows Run key.

The app uses the same code. On Linux it runs `losos sync background on`. On
Windows and macOS it registers itself with `--sync <url>`, and on a phone it
syncs in its own process, on Android under a foreground service. There it asks
`deviceBackups` with its window's session for an app password and keeps it
in the Credential Manager, the Keychain, or on Android in the app's
private files. On Windows the folder is a sync root of the Cloud Files API while it is
watched (`sync/explorer/`): files are whole by default, one that is freed is
fetched again when it is opened, in the version the record names, and the
folder stops being a sync root only when every file is downloaded again. On
Android it is a `DocumentsProvider` (`LososFiles.kt`), on iOS the app's own
folder in Files. There is no File Provider extension for Apple systems: it
needs a signed app with a developer team, and the app is not signed.

LosOS Cloud replaces a computer's app password when the same
computer asks again, so each has one entry under Devices. A phone has no name
to identify it by, so the app adds a number it makes once (`app/syncing/phone.rs`).

## The language server

`losos lsp` answers an editor over the Language Server Protocol on stdin and
stdout (handbook: Help while you write code). It is the one command besides
`losos mcp` whose stdout is a protocol. It opens no keychain and calls no box.
`backend/lsp-core` holds the messages. A language is the `Language` trait of
`backend/editor-core`: `backend/password-rules-core/src/assist/` for password
rules, `backend/code-help-core` for widgets, mini-apps, pages, notes, wiki
pages and code blocks, `backend/yaml-help-core` for workflows, Compose files
and cloud-init, whose keys are in its `api/*.json`,
`backend/settings-help-core` for the box's settings in Nix, JSON and `sh`, and
`backend/formula-help-core` for the formulas in a `.tex` file.
`losos lsp` knows the settings from
`admin-ui/app/tests/fixtures/options.json`, the web UI from the box. For a note
or a wiki page the client reads the folder around the file
(`admin-ui/tui/src/commands/lsp/folder.rs`), and only while a link or a tag is
written. The editors of the web UI ask the same crates as WebAssembly. The
descriptions are the web catalogue's `passwordRules.word.*`, `codeHelp.*`,
`formulaHelp.*` and `pages.block.*`.

## The AI agent companion

`losos agents install` puts `losos mcp --host <url>` into the person's AI
tools (handbook: AI tools on your computer). The companion uses no key and
no access token of the person's. It signs in to LosOS Login with OAuth 2.0
device authorization (RFC 8628) as the public client `losos-companion`
(`modules/identity.nix`). On a computer where `losos` is signed in, it
exchanges that token for the companion's (RFC 8693 token exchange,
`vouches_for` in the clients file, `oauth/exchange.rs`) and nobody is asked.
Otherwise a POST to `/auth/api/oidc/device-authorization` gives a link with the
code in it, the person approves on LosOS Login's consent page after the usual
sign-in (password, and the second factor of a person in `losos-two-factor`;
`losos-locked` is denied), and the client polls `/auth/api/oidc/token` for an
access token (an hour) and a refresh token (30 days from its last use, rotated
at every refresh). Both go into the `companion` keychain item and nowhere else;
no AI tool's settings hold them.

`losos mcp` fetches the box's tool list from the GraphQL field `agentTools`
(one entry per API route in `backend/agents.json`, cached in the companion's
folder for offline boxes). A tool is the field with its name in camelCase
(`mail_send` is `mailSend`), and its listing carries the whole GraphQL
document as `losos/document` in `_meta`, beside `losos/kind` and
`losos/secure`. The tool's arguments are the document's variables, a JSON
body among them as `input`; `confirm` is not one of them. Each call goes
directly to the box's `POST /api/graphql` with `Authorization: Bearer
<access token>` over the pinned TLS certificate, with no envelope.

nginx passes Bearer requests through its authz location. For any token
other than the spare key, lososd accepts it only from loopback, under LosOS
Login and with the `authelia_at_` prefix. It validates the token against
`/auth/api/oidc/introspection` as the confidential client `lososd` (using the
secret created by the identity setup unit and the request's own host, since
the issuer is per host) and caches the result for up to one minute, never
past expiry.

A valid token issued to `losos-companion` runs as the named person under
the `Companion` principal. It can call only routes exposed as tools, never
those marked `never` (tokens, passwords, recovery, clearances and grants),
filtered by the person's `agent-grants.json`: reads are always allowed,
writes require `write`, administrator routes require `admin` and SDSMM
requires `secure`. Destructive tools also require `X-Losos-Confirm: <tool
name>`, which `losos mcp` sends only when the agent supplies a matching
`confirm`. All other calls return 403 with `"agents": true`. `/api/me`
returns `"companion": true`, and messages opened by the companion are not
marked read.

A refresh is made under a lock file in the companion's folder, after reading
the keychain again, because LosOS Login ends the whole sign-in when a used
refresh token is shown twice and several tools may each run a `losos mcp`.
A 401 refreshes once and retries. `losos agents remove`, once the companion
is in no tool, revokes both tokens at `/auth/api/oidc/revocation` and deletes
the item.

On a computer that never ran `losos login`, `--host` names the box and the
client pins the certificate it is shown after the person compares its
SHA-256 with the browser's. Otherwise the host record's pin is used.

The AI tools' own MCP sign-in (OAuth for remote MCP servers) does not fit:
the companion is a local stdio server, and the tools' OAuth is for HTTP
servers that trust a public certificate.

## This computer: LosOS Cloud and LosOS Repos

`losos cloud setup` and `losos repos setup` ask the box for a credential of
the computer's own with the person's LosOS Login session, the one `losos
login` made. No password is asked: LosOS Login asked for it, the second
factor and consent at sign-in.

```graphql
mutation($input: DeviceBackupsInput!) {   # {"device", "only": "cloud"|"repos"}
  deviceBackups(input: $input) {
    cloud { user appPassword path }
    repos { user token path }
    reposOff
    problems
  }
}
```

The credentials are the person's own, in their own accounts (the owner's
are `notshared` and the configuration repository's owner). A LosOS Repos
token named `LosOS on <device>` from an earlier setup is replaced, so
setting up the same computer twice leaves one token. Its scopes are
`write:repository` and `read:user`. `reposOff` means the box runs no LosOS
Repos; 503 means the app cannot be asked yet; 403 with `locked` means LosOS
Login blocks the account until its rules are met. A box from before the
GraphQL API answers 404, and the client says it needs an update.

LosOS Desktop's backups ask `POST /api/devices/backups`, the route behind
that field, for both at once, without `only`, through LosOS Login's device
code sign-in as the client `losos-backups`. A `losos-backups` token lasts ten minutes, has no refresh
token and reaches this route alone.

The older routes, which take the owner's password, stay for other callers:

```text
POST /api/devices/cloud  {"password", "device"}  -> {"user", "appPassword", "path"}
POST /api/devices/repos  {"password", "device"}  -> {"user", "token", "path"}
```

A wrong password is 403 with `wrongPassword: true`, not 401, so a client
does not mistake it for a bad token.

On the computer, `git setup` writes git's global configuration for
`<box>/git`: an empty `credential.<url>.helper` and then `!<losos> git
credential`, so only `losos` answers for the box, and
`credential.<url>.username`. `losos repos credential get` reads git's
`protocol` and `host` and answers from the `kind=git` item; `store` and
`erase` are accepted and ignored. A box with a pinned certificate also gets
`http.<url>.sslVerify false` and `http.<url>.pinnedPubkey
sha256//<base64>` of the certificate's public key, read over the pinned
connection, which is libcurl's form of the same pin. `cloud setup` adds
`<davs location> LosOS Cloud` to `$XDG_CONFIG_HOME/gtk-3.0/bookmarks` once.

