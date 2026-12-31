# Development

## Shell

```sh
devenv shell        # or: direnv allow
devenv test         # pin checks, lint, rust tests, flake eval (no builds)
```

`nix develop` gives the toolchain only, for people without devenv. Both
install the [git hooks](#git-hooks).

| Script                         | Does |
| ------------------------------ | ---- |
| `fmt` · `lint` · `test-rust`   | Format, lint and test every Rust crate in `crates.json` (15 of them) |
| `test-tear`                    | tear property suites |
| `check-flake` · `check-eval`   | Evaluate the flake; force the full module merge |
| `check-pins`                   | Fail if `flake.lock`, `devenv.yaml` and `devenv.lock` pin different nixpkgs |
| `check-crates`                 | Fail if a `Cargo.toml` in the tree is missing from `crates.json`, or the manifest names one that is gone |
| `check-code`                   | The code rules that need only Bun: file length, TypeScript and text rules, no gray text on a screen, the tree's rules, no baseline raised |
| `check-cargo-rules`            | The code rules for Rust that clippy cannot check |
| `build-pkgs` · `build-iso`     | Build the packages; build the installer ISO |
| `build-images` · `build-media` | OCI images; demo QCOW2 and closure ISO (large, opt-in) |
| `vm-tests`                     | All NixOS VM tests (needs `/dev/kvm`) |

`devenv test` does not build packages or the installer ISO, or run VM tests.
Those are separate opt-in scripts.

## Git hooks

`nix/hooks/` holds three git hooks that run CI's gates on the machine
that makes a change, for the files it touches. The paths pick CI's lanes
through `.github/scripts/ci-changes.ts`, so a lane CI would skip is skipped
here too.

| Hook | Runs |
| --- | --- |
| `commit-msg` | refuses an attribution trailer or a session link |
| `pre-commit` | `cargo fmt --check` on every crate; clippy `-D warnings` on each crate the change reaches; `nix/check-lines.ts` on the staged files (none over 200 lines, none of the long files in `nix/line-limit.json` grown); `nix/check-rules.ts`, `nix/check-tree.ts` and `cargo losos-rules` for the other code rules; `nix/check-baselines.ts` when a list of old violations is staged; `nix/check-pins.ts` when a lock or `devenv.yaml` changes; `fix-hashes.py --check` when a `Cargo.lock` or `bun.lock` does; CI's eval job: `nix/check-flake.ts`, the module merge of `install`, `iso` and `edge-gateway`, the ISO and edge image derivations |
| `pre-push` | all of pre-commit over the whole branch against its merge base with `origin/main`, plus the diff-aware checks below, `cargo test` for each crate reached, the tear property suites, clippy for wasm32, `native-app-fmt` when the native app changes, `.#checks.x86_64-linux.losos-admin-ui` (the built SPA and its Playwright suite), `.#losos-handbook` when the handbook changes, and the VM tests the change touches |

The diff-aware pre-push checks run only when the files they read changed,
except `commits`, `hook-proofs-guard` and `code-rules-all`, which always run:

| Check | Runs |
| --- | --- |
| `commits` | every non-merge commit's subject and message: conventional commit subjects (or `Revert "…"`) and no attribution or session lines outside `#` comments |
| `hook-proofs-guard` | refuses a pushed tree containing anything under `.github/hook-proofs/` |
| `code-rules-all` | `nix/check-code.ts` over the whole tree, on every push: a merge commit runs no pre-commit |
| `labeler` | `bun test` in `.github/labeler/` when that folder changes |
| `pr-issue-link` | `bun test pr-issue-link.test.ts` in `.github/scripts/` when the matcher, its tests or its workflow change |
| `bots` | `python3 -m unittest discover -s .github/scripts -p "test_*.py" -v` when the release-channel or package-freshness version scripts or the channel workflows change |
| `handbook-check` | `bun run typecheck` and `bun run check` in `handbook/` when the handbook changes, installing its dependencies first when `node_modules` is missing |
| `hook-proof-test` | the hook-proof verifier's tests in `.github/scripts/` and `nix/hooks/` when the proof code, tests or `hook-proof.yml` change |
| `test:backend/tear` · `test:tools/speedrun/speedrun-tests` | the tear property suites when CI's tear lane is on, skipped without re-running when the rust lane already ran them |
| `native-app-fmt` | `cargo fmt --check` for `admin-ui/app/src-tauri/` when that folder changes; clippy and the native app's tests stay CI-only because they need WebKitGTK |

`devenv shell` and `nix develop` set `core.hooksPath` to `nix/hooks`, and so
does a Claude Code session (`.claude/settings.json`). Anywhere else, run
`bun nix/hooks/install.ts` once per clone. cargo, bun and the Nix linters come
from PATH, or from the flake when they are not on it.

pre-push checks the commit it sends rather than the working tree, using a
temporary worktree when that commit is not a clean `HEAD`. A VM test counts
as touched when its file under `nix/tests/` or a file it references (a
browser script, fixture or `screens/`) changed, and it runs only if its
derivation differs from the merge base's. A pure reformat boots nothing.

With `/dev/kvm`, a VM test is a normal `nix build`; without KVM, the driver
falls back to TCG. `LOSOS_HOOKS_VM` overrides selection (`all`, `none` or a
list of check names). Changes on CI's install lane (installer, disk layout,
boot path) add `losos-iso-install`, which runs the real installer offline
onto an empty disk and boots it. That check builds the full appliance first
and needs about 20 GB of free disk; under TCG without KVM, its two VMs take
about 40 minutes for the install and another 40 minutes for the first boot.

Every check writes its log to `.git/losos-hooks/logs/<time>-<hook>/`, and a
failing one prints its last 40 lines. A check that passed is recorded with the
git tree it ran on, so pushing a commit pre-commit already
checked does not repeat it. `LOSOS_HOOKS_SKIP=check-flake,test:backend`
skips checks by the names the hook prints, and says so; `LOSOS_HOOKS_VERBOSE=1`
streams every check. `git commit --no-verify` skips everything, so the hooks
are only an early check. The required `result` check on `main` is the one that
is enforced (see [CI and releases](ci-and-releases.md#merging)).

### Signed hook proofs

`pre-commit` writes a local record for the staged tree under
`.git/losos-hooks/proofs/pre-commit/<tree>.json` (pruned after 30 days).
After a pre-push run passes, the hook builds `proof.json` with the pushed ref,
commit and tree, the diff-aware lanes and pre-push check results, the matching
pre-commit records for its non-merge commits, tool versions and the signer.

It signs `proof.json` with the developer's SSH or OpenPGP signing key selected
by `git config gpg.format` and `user.signingkey` (SSH also honours
`gpg.ssh.program` and `gpg.ssh.defaultKeyCommand`; OpenPGP honours
`gpg.program` and `gpg.openpgp.program`). Before running the checks it looks
up that key on GitHub and warns clearly when it is not uploaded as a Signing
key, so CI will be able to verify the proof; when offline, timed out or
rate-limited the lookup degrades to a skip notice and the push continues. A
missing signing key stops the pre-push before the checks, printing the
`git config` commands and GitHub settings to add one.

The signed proof is pushed as a parentless commit to
`refs/hook-proofs/<sha>`, outside the branch and pull request diff. An upload
failure only warns, so it never blocks a push. `LOSOS_HOOKS_PROOF_UNSIGNED=1`
uploads an unsigned proof (CI flags it as unsigned), and
`LOSOS_HOOKS_PROOF=off` disables the proof entirely.

`.github/workflows/hook-proof.yml` verifies the proof on pull requests from
the base checkout against the head commit, tree, base and author's GitHub
signing keys, and reports a visible check. It also deletes
`refs/hook-proofs/<sha>` before the pull request can merge, and a cleanup job
removes any remaining proof refs for its commits when the pull request
closes. The `pins` job in `ci.yml` has a tree guard that refuses checked-in
hook proofs under `.github/hook-proofs/` or `*hook-proof*.json` (outside the
proof scripts themselves).

A client-side proof can be forged: the hooks run on the contributor's machine
and the proof is signed there, so it is a deterrent and a visible signal, not
a security boundary. The CI check is advisory, not required by `result`.

A pre-commit with the eval lane on takes about five minutes on four cores,
most of it `check-flake`. Behind a proxy that refuses GitHub's tarball
endpoint, `nix/hooks/flake-inputs.py` fetches disko, impermanence and
home-manager over git and adds them to the store under the hashes
`flake.lock` pins, so the evaluation finds them.

## The 200 line limit

No file is over 200 lines and no Rust function over 100, so that a person
can read and maintain any part of the tree without help.
`nix/check-lines.ts` checks the files: pre-commit runs it on the staged
ones, devenv's `check-lines` and CI's `pins` job on the whole tree. Prose
(`*.md`), data (`*.json`), lock files, translations, licences, vendored code
and binaries are left out by the `exclude` patterns in
`nix/line-limit.json`.

The files that were already longer are listed there with the length they
had when the rule was added. They may shrink and may not grow: a change that
needs more room in one of them splits it first. Split by purpose, so each
new file does one job and its name says which, not at line 200. Pre-commit
then lowers the recorded lengths of the staged files and stages
`nix/line-limit.json` with the commit, so long as the working tree is the
index. With unstaged edits left, run `bun nix/check-lines.ts --update`: it
lowers the recorded lengths of every file and drops the ones that now fit.
It never raises one or adds one.

## The code rules

`nix/check-rules.ts` checks for TypeScript part of the code rules that Cargo's
`cargo losos-rules` checks for Rust: a doc comment (`/** */` or a
run of `//`) is at most five lines, and there are no constants, only enums
(no SCREAMING_CASE top-level `const`). `nix/code-rules/scan.ts` counts each
per file. It runs where the line gate runs, and `nix/code-rules.json` lists
the files that broke a rule when it was added, with their counts: a count may
fall but never rise, and `bun nix/check-rules.ts --update` lowers it after a cleanup.

`nix/check-gray.ts` refuses gray text on every screen: the web pages, the
pages without JavaScript, the sign-in page and the installer's page. Text is
drawn in `text-ink`, and an explanation goes in a `<Hint>` tooltip
(`ui::hint` in the pages without JavaScript). Icons use `text-glyph`.
`bun nix/check-gray.ts --list` prints each finding with its line, and the
counts in `nix/gray-text.json` may only fall.

`nix/check-prompts.ts` refuses a system prompt without the rule on wording.
The web UI's font, Slop Sans, underlines stock AI phrases, and
`losos_ai_guard::Writing` (`losos_ai_core::writing` in `ai-core`) holds the one
text that tells a model to avoid them. Build a system message with
`Writing::with(prompt)`, or with `Writing::left_to(prompt)` where the caller has
decided and says why: the Repos reviewer's search for bugs goes without it,
because its small model then reported bugs in correct code.

Clippy's `all`, `pedantic`, `perf` and `too_many_lines` (100 lines,
clippy's default, counting neither blank lines nor comments) are denied by
`cargo losos-rules --clippy`, which passes its other arguments to
`cargo clippy`. No `Cargo.toml` sets them, and `clippy.toml` may hold only
`doc-valid-idents`.
No `allow` or `expect` attribute turns them off: a function over 100 lines
is split by purpose and every warning is fixed in the code.

## The code rules clippy cannot check

`cargo losos-rules` comes from
[losos-project/common](https://github.com/losos-project/common/tree/main/crates/cargo-losos-rules),
at the commit `flake.lock` pins, so LosOS Desktop has the same rules. devenv
and `nix develop` put it on the PATH. It reads the
members from `cargo metadata` and checks every `.rs` file in them:

- every function is a method of an `impl` or `trait` block; `main`,
  `#[test]` functions and `#[cfg(test)]` code (and `tests/`, `benches/`)
  aside;
- no `const` or `static` item, associated ones included: use an enum;
- a doc comment (`///`, `//!`, `#[doc]` or `/** */`) is at most five lines;
- no one-letter name for a function, type, field or parameter (`i`, `j`,
  `k`, `n`, `x`, `y`, a `Formatter`'s `f`, generic parameters and test code
  pass);
- no `allow` or `expect` attribute, `#![..]` and `cfg_attr` included;
- no `unsafe` block, function, impl or trait;
- every member's `Cargo.toml` says `[lints] workspace = true` and has no
  lint table of its own;
- a crate is `#![no_std]`, or its `Cargo.toml` says why it needs std
  ([decisions/0004-no-std-by-default.md](decisions/0004-no-std-by-default.md)).

The first four were broken in many files when the rule was added, so their
counts per file are kept in `nix/cargo-rules.json`; like the line limit,
a count may fall but never rise, and a file not listed must break none.
`cargo losos-rules --update` lowers the counts after a cleanup and never
raises or adds one. The last four apply everywhere, with no baseline.
`cargo losos-rules --bare` (devenv's `check-no-std`, pre-commit's `no-std`)
builds the `no_std` crates that name no `std-dependency` for
`wasm32v1-none`, which has no std to link. Given files, `cargo losos-rules`
checks only those, and the `no_std` rule on every crate. Pre-commit runs it
on the staged files. Devenv's `check-cargo-rules`, CI's clippy job (the
`small` shard) and pre-push run it on the whole workspace, since a merge
runs no pre-commit.

## Rust

```sh
cargo test   --manifest-path backend/Cargo.toml
cargo losos-rules --clippy --manifest-path backend/Cargo.toml --all-targets
```

Same for the other crates in [`crates.json`](../crates.json). Every one of
them must be clean under clippy and rustfmt. The Nix packages set
`doCheck = false`, so `nix build` runs no tests.

Every crate is a member of one Cargo workspace (`Cargo.toml` at the root,
one `Cargo.lock`, builds in the root `target/`):
[decisions/0003-one-cargo-workspace.md](decisions/0003-one-cargo-workspace.md).
The crate lists behind `fmt`, `lint` and `test-rust` are not typed by
hand: [`crates.json`](../crates.json) says which gates cover each member,
those scripts loop over it, the git hooks read it too (`nix/hooks/lib.ts`),
and `check-crates` refuses a manifest that disagrees with the workspace.

A new lososd route needs a line in `backend/sections.json`, one in
`backend/agents.json` and a field in `backend/graphql/`:
[graphql.md](graphql.md) has the steps.

On pushes to `main`, a CI job runs `cargo fmt` and opens a pull request
with the result (`main` refuses a bot push). On any other branch it
pushes the formatting commit back. Clippy is not auto-fixed.

Another job then rewrites the history so that no commit credits Claude or
links a claude.ai session, and force-pushes the branches and tags that
moved. If `main` changed after your last pull, `git pull --rebase` picks up the
rewritten commits cleanly. A plain `git pull` would merge the two histories.

### tear property suites

`backend/tear` holds tear property suites. Run them with
`cargo test --manifest-path backend/tear/Cargo.toml`, or `test-tear` in
devenv; `test-rust` includes the crate too. Failed cases are saved under
`backend/tear/.tear-failures/`. Replay a printed `tpbt1_…` token with:

```sh
PBT_REPLAY=<tpbt1_ token> cargo test --manifest-path backend/tear/Cargo.toml --test <file> <property>
```

Known-bug properties are `#[ignore]`d; run one with `-- --ignored <property>`.

## Admin UI

From `admin-ui/app/`:

```sh
bun install --frozen-lockfile --ignore-scripts
bun run dev           # set LOSOS_API_ORIGIN to a real box
bun run test:browser
```

The admin UI, the handbook and the design system's React wrapper are Bun
workspaces. Their scripts run on Bun's runtime (`bun --bun`, `bunx --bun`),
never on Node, and their code uses Bun's and the web's APIs rather than
Node's: no `node:` module, `process`, `Buffer` or `require`. Only Bun and
Cargo lint this repository: there is no tsc, nixfmt, deadnix or statix.
`tests/i18n.unit.ts` checks what the catalogue's types used to: every key in
three languages, and every `t("…")` key in the catalogue.

Bun bundles the admin UI. `build.ts` runs `Bun.build` over the pages
(`index.html`, `chat/`, `manage/`, `cloud/`, `kb/`, `wiki/`, and
`guest.html` on its own under `/calls/guest/`) into `dist/`. It uses
Tailwind's Bun plugin and the app's own plugin in `bundler.ts`, which
provides `losos:build` (the build's settings), `?url` imports, the files
and workers that `new URL("…", import.meta.url)` names, and two patches
that keep sonner and MediaPipe from violating the CSP. `bun run dev` is
`dev.ts`, `Bun.serve` with hot reloading over the same pages and plugins
(`bunfig.toml`), and it proxies the APIs to `LOSOS_API_ORIGIN`. The
handbook keeps Docusaurus's bundler, which a Docusaurus site cannot swap.

`build.ts` also turns on Bun's React Compiler, which keeps what a component
drew until something it read has changed. The compiler sees only arguments,
state and context. A component that reads a variable of a module, the clock,
`localStorage` or an object that changes in place would go on showing old
content, so `compiler/` finds those through every function in between and
marks them `"use no memo"` as they are bundled. The build prints how many it
compiled. To have a component compiled, read such a value in a hook or take
it as an argument, and take `t` from `useT()`. A component without `useT()`
that calls `formatDate` or `explain` calls `useLocale()` itself, because its
compiled parent does not draw it again. `tests/react-compiler.unit.ts` holds
both rules. `bun run dev`, the native app's build and `/app-frame/` are not
compiled.

The same build shortens names and spaces but leaves the syntax as written.
With the React Compiler on, Bun 1.4's syntax minifier loses the end of a text
with a fixed value in it: `translate(${x} ${30})` becomes `translate(${x} `.
Bun 1.5.0 keeps it. `tests/minified-text.unit.ts` fails once the Bun here does
too, and `minify: true` can then come back in `build.ts`.

A page has no loading screen. `src/kept/` holds what the pages have read, in
memory, by name. `useKept("mail", readMail)` returns the answer, and while
there is none React does not draw the page: the one before it stays on screen
and keeps working. A second visit draws the kept answer at once and asks the
box again behind it. The read function returns its errors as part of its
answer, and the name says everything it depends on. A card that may be slow
uses `useKeptCard`, which holds the page for a second at most and then draws
without it. Both suspend, so use them in a page the router opens, never in a
dialog or a menu: there, `lastKept` gives the last answer without waiting. A
page exports `readAhead` with what it reads first, and `src/lib/screens.ts`
fetches its code and calls that when a pointer rests on its link. After five
seconds with no answer the page says that the box is not answering, and opens
when it does. `tests/no-waiting.browser.ts` walks the pages with a slow box
and fails on any frame with a spinner, a placeholder or an empty page.

LosOS Chat is a document of its own, so no page before it can stay. It draws
the conversation's name, which the browser kept, and sends the Matrix client's
first questions together (`src/chat/ahead.ts`); a request that no longer
matches what `matrix-js-sdk` asks goes out twice, and
`tests/chat-start.browser.ts` fails on that. On the edge's manage page the
kept answers of a box carry the box's relay in their name (`BoxVia`).

`nix build .#losos-admin-ui` installs `node_modules` from `bun.lock`
(`nix/bun-deps.nix`), then runs `bun build.ts`. `bun run test:browser` is the playwright
check that `.#checks.x86_64-linux.losos-admin-ui` wraps; that check also
fails on any `node:` import. Playwright takes binary data only as a Node
`Buffer`, so the checks give it a file path instead (`stash` in
`tests/harness.ts`), and `wsBytes` for a WebSocket route.

`bun run test:browser` is `tests/suite.ts`: it runs every
`tests/*.unit.{ts,mjs}` and `tests/*.browser.{ts,mjs}` in name order, so a
new test file needs no entry in `package.json`. A failed file does not stop
the ones after it, and the failures are listed at the end. A file that must
stay out goes into `tests/not-in-suite.txt` with its reason. To run one file:
`bun tests/<name>.browser.ts`.

`tests/advanced.browser.ts` renders every option the box declares. Outside
nix it reads `tests/fixtures/options.json`, a copy of the document
`nix/options-doc.nix` generates; refresh it after changing
`modules/options.nix` with

```sh
nix build --no-link --print-out-paths .#checks.x86_64-linux.losos-options-doc
cp "$(nix build --no-link --print-out-paths .#checks.x86_64-linux.losos-options-doc)" \
   admin-ui/app/tests/fixtures/options.json
```

`nix flake check` and `nix/tests/admin-ui.nix` use a freshly generated
document. `losos lsp` is built with the fixture, so with a stale one it
suggests the options of an older LosOS.

## VM tests

CI cannot run these (no KVM on hosted runners). Run them locally before
merging changes to the modules, daemon or installer:

```sh
devenv shell vm-tests
nix build .#checks.x86_64-linux.losos-admin-daemon
nix build .#checks.x86_64-linux.losos-install
```

Also build the system closure locally:

```sh
nix build .#nixosConfigurations.install.config.system.build.toplevel
```

One flake check is not a VM. `losos-invariants` (`nix/tests/invariants.nix`)
evaluates the published `install` configuration and asserts the option values
that must stay set even when a default changes: garbage
collection, the boot-menu cap, the unlock mode, the `#install` fragment.
`nix flake check --no-build` runs it, and so does `nix/check-flake.ts`, the
same evaluation a few attributes per process, which CI's eval job and
`check-flake` use. One process evaluating every VM test passes 13 GiB, more
than a GitHub runner has. Either way it fails without building anything.

`losos-nginx-headers` (`nix/tests/nginx-headers.nix`) runs in the same way. An
nginx location with an `add_header` of its own drops every header its server
sends, so such a location must repeat the security headers listed in
`modules/nginx-headers.nix`. The check names the location that leaves one out.
gixy checks the same list again when `nginx.conf` is built.

## Pull requests

The template in `.github/pull_request_template.md` sets the parts of the description:
Before / After prose, a screenshots table, How, Tested, notes for the
reviewer. Keep every section.

Screenshots are required for any change a person can see: the admin UI and
the wizard, the installer and the tty1 banner, LosOS Cloud, LosOS Repos, the LosOS Login
theme, the handbook and docs pages. Take a Before and an After per screen at
the same window size and in the same state, so the only difference is the
change, and drag them into the table. A change with nothing visible says
"No visible change." under that heading, and why.

Under Tested, list what ran and what did not. The VM tests need KVM, so
say so when they did not run.

## Lock files and hashes

- `flake.lock` pins the nixpkgs that builds the appliance; `devenv.lock` the
  one that lints and tests it. Update them together.
- Nix fetches each crate by the checksum `Cargo.lock` gives it
  (`nix/cargo-vendor.nix`), so a change to that lock needs no new hash. Two
  things do have one: a Git crate, by commit in `nix/cargo-git-hashes.json`,
  and the Bun workspace, as the `outputHash` in `nix/bun-deps.nix`. After
  moving a Git crate or changing `bun.lock`, `.github/scripts/fix-hashes.py` rewrites the hashes of the
  lock files that differ from `origin/main` (`--all` for every one, `--check`
  to only report). On a pull request from a branch of this repository,
  Dependabot's included, `dependency-hashes.yml` runs it and pushes the
  result to the branch; on a push to `main` that still carries a stale
  hash, it opens a pull request with the fix.
- Dependencies are cloned shallow by default. A `git+https` flake input
  carries `&shallow=1`, and `check-pins` fails on one that does not; write
  `&shallow=0` only for an input whose history is read (`revCount`, a tag
  lookup). The tools that fetch a dependency over git themselves (the
  installer's clone, the box's update fetch, `nix/hooks/flake-inputs.py`,
  Diagrams' qemu-wasm checkout) fetch with `--depth 1`. Cargo's git
  dependencies are the exception: Cargo can clone them shallow only on
  nightly (`-Zgit=shallow-deps`), and Nix fetches them through a
  fixed-output derivation anyway.

## Handbook

The handbook is `handbook/` in the repository.
[For developers](../handbook/docs/reference/for-developers.md) says how to
preview and build it, take its pictures and translate a page. Every push to
`main` publishes it, and every box builds its own copy. This page and
[CI and releases](ci-and-releases.md) stay out of it: they are notes for
the people working on LosOS, not for owners.

### Pages without JavaScript

The plugin `handbook/src/plugins/no-js/` runs at the end of every handbook
build. It writes stylesheets into `assets/no-js-<hash>/` and links them from
a `<noscript>` in each page, so a browser with JavaScript never asks for
them. `pages.css` holds the dark colours and the folded sidebar, which a
script switches on elsewhere, and the controls that need no script are in
`src/shell/plain.tsx`.

On the public site it also writes one stylesheet each for the front page and
`/companies`, which plays the page's scroll motion with CSS scroll timelines:

- The motion comes from the same files the script runs, such as `story.ts`,
  `order.ts` and `river-scene.ts` in `components/lander/`, and `acting.ts`,
  `office.ts` and `plan.ts` in `components/company/`. The plugin samples them
  and writes keyframes, so a changed timing changes both versions.
- What a script draws on a canvas is a picture made at build time
  (`pictures.ts`). The salmon's 24 tail beats are `coho-swim.webp`; run
  `bun scripts/swim-sheet.ts` in `handbook/` when the fish or its bend
  changes.
- What a script adds to the page is in `components/lander/no-script.tsx`.
- The build stops when a stylesheet names a `data-scene` or `data-part` that
  the page no longer has.
- A browser without scroll timelines (Firefox before 159, Tor Browser), or a
  reader who asked for less motion, gets the still page.

After a change to a landing page, scroll it with JavaScript off too, at
1280x800, 720x900 and 390x844.

## Gotchas that fail silently

Each of these caused a real fault once. `.claude/CLAUDE.md` carries the
one-line rule, and this is the reasoning behind it.

- **Three hardening settings are omitted**, even though hardening checklists
  include all three. `rp_filter` is `2`
  (loose), not `1`. Strict mode drops the multicast replies that make an
  SSH-less box reachable.
  `user.max_user_namespaces` stays non-zero, because zero stops rootless
  Docker and Podman. `/tmp` is not `noexec`, because nix builds execute there and
  the nightly unattended rebuild is the box's only way to repair itself.
  `nix/tests/hardening.nix` asserts all three absent, so "fixing" one fails a
  test instead of making a box unusable.
- **`fileSystems."/tmp"` does not mount anything.** NixOS masks `tmp.mount`
  unless `boot.tmp.useTmpfs` is set. The declaration produces no mount and no
  error, and `/tmp` inherits the root filesystem's options. Finding this took
  one extra VM-test run.
- **The allocator preload file is `/etc/ld-nix.so.preload`**, read by NixOS's
  patched loader. The glibc-standard `/etc/ld.so.preload` never exists here.
  An assertion on the standard path passes when the allocator is off and
  fails when it is on.
- **`losos-ctl grow` runs three commands, and only their order matters.**
  `resize2fs` asks the LUKS *mapping* for its size. Run before `cryptsetup
  resize`, it reads the pre-grow size, prints "Nothing to do!" and exits 0.
  And `lvextend -l 77` without the `+` is an absolute extent count, which
  *shrinks* a larger volume and destroys a mounted ext4 on it.
  - `lososd` needs lvm2, cryptsetup and e2fsprogs on its unit `path`, or the
    first step fails with "No such file or directory". The same goes for
    `curl`, which the store's lookups shell out to. `path` **replaces**
    PATH, so no binary is on it by accident, and with a missing one the owner
    sees a feature that never works and shows no reason.
  - `nixos-rebuild` is on that list for the same reason. systemd-run
    resolves a bare command against the *caller's* PATH, so without it every
    Apply failed before the rebuild unit existed.
  - lososd must not get `ProcSubset=pid`. It hides `/proc/devices`, and vgs
    exits 4 without it.
  - `nix/tests/invariants.nix` checks both of the last two.
- **The LUKS keyfile is hex text and must stay NUL-free.** disko passes
  `passwordFile` to `luksFormat` as `<(echo -n "$(cat FILE)")`, a command
  substitution that drops NUL bytes and a trailing newline. The initrd
  (`/crypto_keyfile.bin`) and `systemd-cryptenroll --unlock-key-file` read
  the file raw. The installer used to write 4096 random bytes, so on nearly
  every install the volume was formatted with one key and unlocked with
  another. That failure did not appear until `nix/tests/tpm.nix` enrolled the chip.
  `ensure_keyfile` now writes 2048 random bytes as 4096 hex characters. Don't
  "harden" it back to raw bytes, and don't put a newline in it.
- **The LUKS key file must not be under `/root` or `/home`.** `lososd` runs
  with `ProtectHome=true` so a compromised request handler
  cannot read either data domain. That hides `/root` too. `cryptsetup resize`
  then fails with "Failed to open key file", *after* `lvextend` has already
  grown the volume. `/etc/keys/persist-keyfile` is the path every part uses.
  `disko.nix` formats from it, the installer keeps it inside `/persist` on both
  unlock paths, `daemon.nix` passes it as `LOSOS_LUKS_KEYFILE`, and
  `nix/tests/resize.nix` uses it instead of a fixture of its own, so a
  difference between the four does not go unnoticed.
- **`lososd` is restarted mid-rebuild.** `nixos-rebuild switch` restarts the
  changed `lososd.service` and kills the watcher thread that was tracking the
  rebuild. `Daemon.startSupervisor` re-attaches on daemon startup: if
  `state.json` says `Building`, it spawns a fresh watcher for
  `losos-rebuild-<job>`. Without this the rebuild reads `building` forever.
  Don't drop the re-attach.
- **The admin routes deny loopback** (`lanOnly` in
  `containers.nix`). Master-proxy tunnel traffic reaches the front vhost
  *from 127.0.0.1* (the tunnel client's `local`), so the LAN-only guard on `/`,
  `/assets/`, `/setup/` and `/api/` must not allow loopback. A
  `curl localhost/` on the box or in a VM test therefore returns 403.
  "Fixing" it with `allow 127.0.0.1` exposes the whole admin interface to the
  internet whenever `losos.proxy.enable` is on. Test against lososd's :8082
  directly, or curl with a LAN source address.
- **Sign-in is LosOS Login (`losos-login`), over a people file lososd writes.**
  People sign in at `https://<host>/auth/` (`modules/identity.nix`,
  `modules/login.nix`). nginx queries LosOS Login before every `/api/`
  request (`auth_request`) and passes `Remote-User`, which lososd trusts only
  from loopback when `LOSOS_IDENTITY=losos-login` is set. lososd is the sole
  writer of `/var/lib/losos-identity/users.yml` (`backend/src/people.rs`,
  argon2id hashes), and `losos-login.service` starts only after that file
  exists.

  Requests carrying `Authorization: Bearer` bypass LosOS Login in nginx's
  authz location and are verified by lososd directly, keeping the spare key
  working when LosOS Login is down; preserve that bypass and the spare-key
  sign-in dialog. Route permissions come from `backend/sections.json` (read
  by `backend/src/sections.rs` and nginx; unlisted routes are admin only),
  tested by `nix/tests/identity.nix`. `backend/src/signin.rs` holds only the
  LosOS Cloud login helpers for `losos cloud setup`, `losos repos setup` and
  the pin picker: pass the password in a Basic header over loopback (never
  `curl -u`, which exposes it in argv), and keep `signin::validate_candidate`
  checking shape only.
- **Hand-written widgets run in `/widget-frame/`, never in the admin page.**
  `<iframe sandbox="allow-scripts" src="/widget-frame/">` draws the owner's
  HTML and script (`backend/src/look.rs`, `GET/POST /api/look*`). The frame
  is in `admin-ui/app/src/widgets/hand-frame.tsx` and its page in
  `admin-ui/app/public/widget-frame/`. The isolation depends on two things. There is
  no `allow-same-origin`, so the frame is an opaque origin with no token and
  no API. And the `~^/widget-frame/` entry of nginx's header map in
  `containers.nix` is the one path served under a permissive CSP. An
  `<iframe srcdoc>` or a `blob:` document would inherit the admin page's
  strict policy and refuse the inline script just the same, so don't
  "simplify" the frame into one. `nix/tests/front-vhost.nix` asserts the entry and
  that the strict policy still covers everything else.
- **The admin token is a credential, not a NixOS file.** The boot unit of
  `modules/credentials.nix` makes it at first boot (64 hex characters) and
  seals it as `admin-token` in `/etc/credstore.encrypted`; lososd reads it
  from `$CREDENTIALS_DIRECTORY/admin-token`. `losos.admin.tokenFile` is only
  where an older build kept it, imported once and deleted. Don't try to
  declare it as a store path. Every other secret of the box is a credential
  the same way: a module declares it under `losos.credentials.entries`,
  names the units that read it, and lists any plaintext file an older build
  used under `legacy`.
- **Containers have no distinguishable source address.** The box's containers
  share the host's network namespace, and nginx sees them as `127.0.0.1` or the LAN IP. The old nspawn
  design gave containers their own subnet, which the `lanOnly` guard denied
  first. LosOS no longer has it. Never write a `deny` rule for a container
  subnet, because it cannot match.
- **The edge enforces the compute window, in the appliance's time zone.**
  Only the edge can write the NoSchedule taint (NodeRestriction lets no one
  else), so the comparison runs on a machine that is not the owner's: an edge
  VPS on UTC against an appliance shipping `Europe/Berlin`. The zone is
  therefore sent with the two bounds (`--window-tz`, `ComputeWindow.tz`),
  and the edge evaluates each node with `TZ="$tz" date`. Before that it read
  its own clock. A 23:00 to 07:00 window entered in Berlin was enforced from
  00:00 to 08:00 in winter and 01:00 to 09:00 in summer, moving by an hour at
  each DST change. That let strangers' pods run in the first hours of the
  owner's working day, which the feature exists to prevent. Don't
  hoist `now` back out of the per-node loop in `modules/edge.nix`. It is per
  node because the zone is.
- **The market is the registrar's third opt-in.** `/market/*` (USDC
  and coins, `edge/registrar/src/market.rs`, [Market](../handbook/docs/in-depth/market.md)) answers 503
  unless `losos.edge.market.enable` is set, and 403 unless
  `losos.edge.tenants.<id>.market` is. `modules/edge.nix`'s `tenantsJson`
  hardcodes its attributes, so the `market` key must stay listed there, or
  every trade gets a 403 with no explanation.
  - A paid order is an entitlement. A storage order is one Swarm service,
    `rest-ord-<hex>`, and a volume on the seller's box; a second creation's
    409 counts as done, and a lapse stops the server and keeps the volume.
    Compute is a ledger credit only.
  - Listing and ordering depend on what the seller's node already shares
    (`Sharing`, from the registry's compute windows). The market is a way to
    be paid for the mesh, not a second product.
  - The admin UI reaches it through lososd's `/api/market*` relay
    (`backend/src/market.rs`). The relay answers 200 `{available:false}`
    rather than 404 when the market is off, because the SPA treats a route that
    answered 404 once as "route not served" from then on.
  - The registrar holds no key that can spend: buyers pay into the escrow
    contract, and a payment moves only with two of three keys (the buyer's
    box, the seller's box, the edge's releaser). The RPC URLs and the
    releaser key reach it as sealed credentials through
    `LoadCredentialEncrypted=`; a missing blob reads as `unsealed` and that
    network answers 503.
  - The box sends its UUID with its payout address and coin keys, and the edge
    uses it to confirm the box's domains. It is a SHA-256 derivative of the
    recovery code (`backend/state-core/src/box_id.rs`), never the code itself.
- **Any edge enables sharing; only an *official* edge enables the market.**
  lososd scans for edges (`backend/src/edge.rs`: DNS-SD `_losos-edge._tcp`,
  plus an opt-in `losos.proxy.registrarUrl` when set, probed on `/health`).
  With none in reach
  it refuses to turn `sharingMyStorage` or `cluster.enable` on (409
  `edgeRequired`). The refusal applies only to turning things on, so a box
  can always leave. Joining the mesh also needs the tunnel on and a name
  other than the stock `losos` (or the `mattbox` older boxes shipped), the two things `modules/cluster.nix`
  asserts; lososd refuses the apply first (409 `meshNotReady`) and the Mesh
  pane greys the switch with the reason.
  - On top of that, lososd checks each answering edge as an open gateway
    (`GET /passport?nonce=`, then `POST /passport/attest`;
    `backend/access/src/gateway/check.rs`, the edge's half in
    `edge/registrar/src/gateway.rs`): the owner's OpenPGP passport, the
    TPM's endorsement certificate against `losos.proxy.gateways.tpmRoots`,
    a quote over PCRs 4, 11 and 15 showing a published image
    (`losos.proxy.gateways.images`) and the measured settings, and LosOS's
    payout addresses (`losos.proxy.gateways.payouts`). An edge counts as
    official only if all of it passes. The market relay refuses everything
    else (`{available:false, reason:"noOfficialEdge"}`, 409
    `officialEdgeRequired`). Proof of tampering disables the edge on that box
    permanently (`/var/lib/losos/gateways.json`).
  - `nix/gateway/images.nix` and `nix/gateway/payouts.nix` are **empty on
    purpose** until a gateway image boots as a unified kernel image and
    LosOS's addresses are written. Until then nothing is official and the
    market is off.
  - `losos-registrar passport {statement,settings,measure,check}` are a
    gateway owner's tools; `nix/tests/open-gateway.nix` builds a temporary TPM
    maker and passports for the VM tests. `losos.edge.passport.enable`
    is the edge side. `docs/provisioning/edge-identity/README.md` is the
    runbook.
  - `losos-registrar provision {whoami,token}`
    (`edge/registrar/src/provision.rs`) runs **on the operator's own
    machine** and signs the operator in with GitHub's OAuth device flow
    (public client id only, no secret). It refuses unless the account's
    *numeric id* is in `edge/registrar/operators.json`, which is compiled
    into the binary.
  - The operator's machine has no Nix store, so `.#losos-registrar-static`
    (`pkgsStatic`, musl, the same vendored crates) is the binary for it. CI's
    `publish-tool` job pushes it to GHCR as `images:<channel>-x86_64`
    (`losos-registrar` and `SHA256SUMS`, one layer each), and the proxy
    serves it at `/updates/<channel>/x86_64/<file>`. That is the one route
    of the LosOS Desktop proxy that serves plain files. The runbook has
    the curl line.
- **`system.stateVersion = "26.11"` is set once.** It matches the
  nixos-unstable this flake tracks. Don't change it.
- **The `result` symlink is a `nix build` artifact** pointing into
  `/nix/store`. It is gitignored and never committed.
