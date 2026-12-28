# losos, the terminal client

`losos` manages a LosOS box or edge from a terminal, without SSH. It has the
web UI's panes, words, colours and salmon. A box signs in through LosOS Login
and then calls the box as that person. Requests to an edge still use one sealed
envelope each. The wire contract is in
[docs/terminal-access.md](../../docs/terminal-access.md) and, for an edge,
[docs/edge-terminal.md](../../docs/edge-terminal.md).

## Builds

`cargo build` makes the desktop client: a TTY program, whose full-screen view
uses raw mode and the alternate screen (src/tui/term.rs). The wasm32 build is a
second build of the same crate (nix's `losos-tui-wasm`). It has only the reads
and commands a page can call against the box's GraphQL API, not the TTY. A
browser page has no terminal, so the tty-only code is `#[cfg(not(target_arch =
"wasm32"))]` and the browser build answers those calls with the same
needsTerminal problem the desktop's non-TTY runs get: `run` and `read_hidden`
keep their names, no call site branches. The clearest example of that split is
the pty test suite (tests/terminal.rs): it is desktop-only and gated, while
every other suite compiles under wasm32 too.

## Install

On a 64-bit x86 Linux computer:

```sh
tag=$(curl -fsSL 'https://api.github.com/repos/dasmatus/losos/releases?per_page=1' | sed -n 's/.*"tag_name": "\([^"]*\)".*/\1/p')
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag"
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag.sha256"
sha256sum -c "losos-linux-x86_64-$tag.sha256" && install -Dm755 "losos-linux-x86_64-$tag" ~/.local/bin/losos
```

That takes the newest release from GitHub and checks it against its
published SHA-256. [install.ts](install.ts) does the same with more checks:
it takes `LOSOS_TAG` for another release, puts the program in
`/usr/local/bin` when run as root, never runs sudo, and says when
`secret-tool` is missing. CI bundles it to plain-ESM `install.mjs` with `bun
build --target=node`, so any node runs it. Beside a `losos` and its
`SHA256SUMS`, as in CI's build, it installs that one instead.

`losos self-update` and `install.mjs` also check the release's signature against
the key in `release-key.pem`
([how it is made](../../docs/provisioning/release-key/README.md)).

`losos` keeps your keys and tokens in the desktop's keychain through
`secret-tool`. The package is `libsecret-tools` on Debian and Ubuntu and
`libsecret` on Fedora and Arch. It works with GNOME Keyring, KWallet and
KeePassXC. There is no plain-file fallback: with no Secret Service, `losos`
says so in one sentence and exits non-zero.

## Use

```sh
losos login https://mattbox.local   # LosOS Login, in the browser
losos                               # the full-screen view
```

On a box, `login` signs in with LosOS Login, the same device-code flow as the
companion (`losos-tui`). It prints a link and a code. Open the link, sign in as
you always do, and approve **LosOS terminal**. The client keeps the access
token (an hour) and the refresh token (30 days) in the keychain, refreshes the
pair when the access token runs out, and sends each call as `Authorization:
Bearer`. The box treats that token as you, so your role decides which panes you
see. `losos logout` revokes both tokens on the box and deletes them from the
keychain.

A box answers HTTPS with its own self-signed certificate. `login` shows its
SHA-256 and, when you agree, keeps it. Every later call takes that certificate
or one signed by a public certificate authority, and stops with a warning on
any other. `login` again pins the new one. A script confirms the certificate
with `--fingerprint`.

An edge still uses the sealed envelope: `losos key import`, then `login` with
the host key and a token. A box that still has one of those old access-token
sign-ins in the keychain is told so. `losos login` replaces it; `losos logout`
removes it. There is no other way to sign in to a box.

The commands:

| command | what it does |
|---|---|
| `losos [open] [url]` | the full-screen view of a box or an edge |
| `losos login <url>` | sign in to a box with LosOS Login, or pin an edge |
| `losos logout <url>` | sign out of a box, or remove an edge |
| `losos auth login`, `losos auth logout` | the same two, with the url left out when there is only one host |
| `losos auth status`, `losos auth token` | who the box says is signed in; its access token, for another program |
| `losos hosts` | the hosts you are logged in to |
| `losos key import <file.asc>` | keep a secret key that can sign and has an encryption subkey |
| `losos key import --gpg <id>` | the same, exported from gpg |
| `losos key list`, `losos key remove <fpr>` | the keys you keep |
| `losos graph <document> [variables]` | one GraphQL query to a box, `-` to read it from stdin; prints the data as JSON, exits 1 when the box refuses any of it |
| `losos call <METHOD> <path> [json]` | one request, which is how an edge is called; prints the inner status and the JSON, exits 1 on 400 or more |
| `losos edge secret list` | the edge's sealed credentials |
| `losos edge secret set <name>` | seal a new value, typed without echo or piped on stdin |
| `losos edge reconcile` | have the edge write its routing config again now |
| `losos edge escrow releaser` | the escrow key's address, its ETH on each network and whether each escrow takes it; `--new` makes the key on the edge, `--replace` makes another |
| `losos ci setup --edge <url>` | give a GitHub repository its own key and token for the edge |
| `losos cloud setup` | put LosOS Cloud in the file manager, with an app password of this computer's own in the keychain |
| `losos repos setup` | let git clone and push to LosOS Repos with a token of this computer's own, through `losos repos credential` |
| `losos self-update [--check] [--tag <tag>] [--force]` | replace this losos with a newer published release, verified against its published checksum |
| `losos --version`, `losos --help` | |

Options:

- `--host <url>` picks a host when you are logged in to more than one.
- `--lang en|sk|de` sets the language. Without it, `LC_ALL`, `LC_MESSAGES`
  and `LANG` decide.
- `--theme dark|light` sets the colours. Without it, `COLORFGBG` decides, and
  dark is used when that is unset.
- `--key <fingerprint>` picks the signing key at login; a box needs no GPG key for the terminal, `login` only probes the address and pins the certificate.
- `--json` writes one JSON object per line instead of text, for a program that
  runs `losos`.
- `-v`, `-vv`, `-vvv` log what the client does to stderr, without timestamps.
  `LOSOS_LOG` takes a full tracing filter instead
  (`LOSOS_LOG=losos=debug,ureq=debug`). Tokens, keys and secrets are never
  logged. While the full-screen view is open, log lines are held back until it
  closes.

Errors are miette reports: what went wrong, why, and what to do next.
`NO_COLOR` turns their colours off. The exit status is 1 for an error, 2
for a refused host key or a usage mistake, and 130 when you cancel.

For a key protected by a passphrase, `losos` asks once per run and never stores
the answer. `LOSOS_PASSPHRASE` supplies it to a script.

In a script, a box's `login` prints the link and waits for the approval.
When the certificate is the box's own, confirm it with `--fingerprint` and
the SHA-256 your browser shows. An edge still takes its host-key
fingerprint on the command line and the token on stdin:

```sh
losos login https://mattbox.local --fingerprint "<the certificate SHA-256>"
printf '%s\n' "$TOKEN" | losos login https://register.example --fingerprint "<the edge host key>"
```

### The full-screen view

The box's panes are the web UI's: Overview, Storage, Mesh, Apps, Network,
Security, Advanced, History, Backup and About, and one of its own, This
computer, which runs the two setups above. The sidebar keeps the panes the
signed-in person's role opens and hides the rest, the same split as the
admin pages. Advanced only shows values
here. Settings changes stay a draft until Apply, and Apply asks before the
box rebuilds itself. Access tokens, the market, the Lab and anything that wipes data
stay in the web UI. An edge has two panes. Overview lists its tenants with
their last heartbeat and shows which opt-ins are on, with a Reconcile
action. Secrets lists the sealed credentials and sets new values.

Keys: arrows or `j`/`k` to move, Enter to open or change, Tab between the
sidebar and the pane, `/` to search the panes the way the web sidebar
does, `a` to apply, `d` to discard, `r` to refresh, `?` for help, `q` to
quit. The footer shows the ones that apply.

### CI

`losos ci setup --edge <url> [--repo owner/name]` gives a GitHub
repository its own access to an edge you are already logged in to. The
repository is `dasmatus/losos` unless you name another.

1. It makes a new curve25519 key, `LosOS CI <owner/name>`, with no
   passphrase. It is never your own key.
2. It prints the public half and the fingerprint. Add the key to
   `losos.edge.access.gpgKeys` in the edge's configuration, rebuild the
   edge, and make a token bound to it on your own machine:
   `losos-registrar provision token create --edge <url> --name ci --key <fingerprint> --scope full`.
3. It asks for that token, without echo.
4. With `gh` installed and signed in, it sets the secrets
   `LOSOS_CI_GPG_KEY` and `LOSOS_EDGE_TOKEN` and the variables
   `LOSOS_EDGE_URL` and `LOSOS_EDGE_HOST_KEY` on the repository, each value
   on gh's stdin, never in its arguments. Without gh it prints the four
   names to add by hand, and their values only with `--print`.

`ci setup` also keeps the CI key in your keychain, like any imported key,
so you can rotate it later.

On the runner, set `LOSOS_CI=1`. `losos call` and `losos edge ...` then read
the key, token, URL and pinned host key from those four variables and never use
a keychain. `edge secret set` reads the value from stdin. Without `LOSOS_CI=1`,
`losos` ignores the four variables.

```yaml
- run: printf '%s' "$VALUE" | losos edge secret set usdc-rpc-base
  env:
    LOSOS_CI: "1"
    LOSOS_CI_GPG_KEY: ${{ secrets.LOSOS_CI_GPG_KEY }}
    LOSOS_EDGE_TOKEN: ${{ secrets.LOSOS_EDGE_TOKEN }}
    LOSOS_EDGE_URL: ${{ vars.LOSOS_EDGE_URL }}
    LOSOS_EDGE_HOST_KEY: ${{ vars.LOSOS_EDGE_HOST_KEY }}
    VALUE: ${{ secrets.USDC_RPC_BASE }}
```

## Develop

A member of the repository's Cargo workspace. It uses clap
(derive) for the command line, miette for errors, tracing with
tracing-subscriber for logs, ratatui for the full-screen view, and
`losos-access` (`backend/access`) for the envelope, the same crate the box
and the edge open it with.

```sh
cargo test     --manifest-path admin-ui/tui/Cargo.toml
cargo clippy   --manifest-path admin-ui/tui/Cargo.toml --all-targets -- -D warnings
cargo run      --manifest-path admin-ui/tui/Cargo.toml -- --help
cargo run      --manifest-path admin-ui/tui/Cargo.toml --example screenshots
nix build .#losos-static   # the binary install.mjs fetches: musl, no dynamic library
```

`build.rs` reads the web UI and turns four things into Rust: the catalogue
in `admin-ui/app/src/i18n`, the light and dark palette from `tokens.css`
(truecolor, with a 256-colour fallback), the panes' search words from
`panes.ts`, and the salmon from `salmon-128.png` as half-block art.
`LOSOS_UI_DIR` points it at another copy of `admin-ui`. Strings only the
terminal needs are in [src/i18n/messages.rs](src/i18n/messages.rs), each in
English, Slovak and German.

The tests run against a mock box and edge in `tests/common`, which open calls
with `losos-access` and make the server's checks in the contract's order, over
plain HTTP and over TLS with a self-signed certificate. A fake `secret-tool`
and a fake `gh` in `tests/fake-bin/` replace the real ones. The suites cover:

- the envelope: what the client seals is what the box opens, and another
  signer, a stale call or a replay is refused; an answer for another nonce
  or signed by another key is refused too;
- the commands end to end, including `ci setup` and `LOSOS_CI=1`, and the
  answers a refusal, a changed host key or a stale call get;
- the certificate pin: taken at login, kept, and refused when it changes;
- `cloud setup` and `git setup` over TLS: the keychain items GVfs looks
  up, the bookmark, git's configuration with the key pin, and
  `git credential get` answering from the keychain (a real `git` writes
  and reads the configuration);
- the keychain;
- every pane, drawn into a buffer, in three languages, and that every
  catalogue key the sources name exists;
- `install.ts` (as the bundled `install.mjs` its users run);
- the built binary in a real pseudo-terminal (util-linux `script`): the
  login screen, the full-screen view with its raw-mode keys, the hidden
  prompt of `edge secret set`, and the exit statuses. `LOSOS_BIN` runs
  this one against another build, which is how CI checks the static binary
  it publishes.

The screenshots example draws twelve screens in both themes at 120 by 36, turns
each buffer into HTML and has Chromium save a screenshot of it in
`.github/screenshots/tui/after/`. `LOSOS_SHOTS` sets another folder and
`LOSOS_CHROMIUM` another browser.
