# CI and releases

CI is `.github/workflows/ci.yml`. It runs the same commands as the devenv
scripts, written out directly, because running jobs through `devenv shell`
was too slow. After a change to one, change the other by hand.

The CI jobs that use Nix, and the two that publish to the cache
(`publish-binaries.yml`, `publish-system.yml`), run in the CI image of
losos-project/common, `ghcr.io/losos-project/common:latest` (its
`ci/README.md` says what is in it). Three rules for such a job:

- It needs `options: --privileged`. The image turns Nix's build sandbox off
  and `setup-nix` turns it back on, because the paths built here are signed
  and served to boxes. Without the option every build stops with an error.
  The option also passes `/dev/kvm` in.
- Everything runs as root and there is no `sudo` and no `apt`. Take a tool
  from the flake (`nix build --inputs-from . nixpkgs#…`), or add it to the
  list in `.github/actions/setup-nix/container.sh` when many steps call it.
- `${{ runner.temp }}` names the host's folder. Use `$RUNNER_TEMP` in a step.
  A service container is reached by its name, not on `127.0.0.1`.

Some jobs stay on the bare runner: `release-media`, because it clears the
runner's disk and calls its Docker; `solana-escrow`, because Anza's prebuilt
compiler needs the runner's rustup and libstdc++; and the bots and the jobs
that take a few seconds and need no Nix. There `.github/actions/setup-nix` installs Nix.
On both it writes `.github/actions/setup-nix/nix.conf` into
`/etc/nix/nix.conf`. Nix ignores `NIX_CONFIG` from untrusted clients, and a
build that misses the cache compiles from source without printing a message.

## Jobs

- clippy and rustfmt (rustfmt checked on pull requests only)
- Rust tests for both crates
- flake evaluation
- package builds
- the installer ISO, built on every push and then booted under OVMF and
  SeaBIOS by `nix/tests/iso-boot.py`. A boot passes when the installer sends a
  DNS query for `github.com`. On timeout, the job uploads a screenshot.
- discovery: a netboot test box (`nix/tests/discovery/box.nix`, LosOS Cloud
  and the Windows share) built once, then booted in QEMU on an Ubuntu, a
  macOS (Apple silicon) and a Windows Server runner, on a tap, vmnet-host and a TAP
  adapter. `nix/tests/discovery/check.py` claims it and asks each system
  with its own tools whether it lists the box once (Avahi, Bonjour, File
  Explorer's Network view), mounts the owner's SMB share and LosOS Cloud's
  WebDAV address, and reads and writes a file through both. Then it switches
  the share off over the box's serial console and checks that the WebDAV entry
  replaces the SMB one. Windows Server's WebDAV redirector needs
  a restart to install, so where it is missing the Windows job checks WebDAV
  over HTTP and says so. `devenv shell discovery` runs the Linux job locally.
- `losos-registrar` for the dev machine, a static musl build pushed to GHCR
  on every push to main and every tag and served by the proxy (below)

## What a pull request runs

A pull request runs only the jobs its files reach. The `changes` job lists
the pull request's files and `.github/scripts/ci-changes.ts` maps them to
lanes, one per group of jobs:

| Lane | Jobs | Turned on by |
|---|---|---|
| `rust` | clippy, rustfmt, the crate suites | the twelve crates, and the web UI files `admin-ui/tui/build.rs` reads |
| `tear` | the tear property suites | `backend/tear/`, `backend/edge-path/` |
| `wasm` | clippy for wasm32 | `backend/plugins/`, `admin-ui/lab/` |
| `solana`, `evm` | the escrow programs | `edge/contracts/`, `edge/registrar/` |
| `eval` | the flake evaluation | anything but Markdown, Rust, pictures, `docs/` and `.github/` |
| `ctl` | `losos-ctl` | the backend crate |
| `ui` | registrar, admin UI, handbook, browser checks | `admin-ui/`, `handbook/`, `edge/registrar/`, the GraphQL schemas (`backend/graphql*/`) |
| `tui` | the static `losos` client | `admin-ui/tui/` and what its build reads |
| `images` | the OCI image that serves sold storage | `nix/images.nix` |
| `mail` | LosOS Mail's server | `nix/stalwart.nix` |
| `iso` | the ISO and its boot tests | the modules the ISO imports, the installer, the signing tool |
| `install` | install from the medium and boot the installed disk | the modules the installed system imports, the installer, the signing tool |
| `discovery` | the discovery box and its three runners | the modules `nix/tests/discovery/box.nix` imports, LosOS Cloud, the Windows share |

`flake.nix`, `nix/packages.nix` and `nix/bun-deps.nix` turn on every lane
that builds with Nix. A change to CI itself or the toolchain (`ci.yml`,
`.github/actions/`, `flake.lock`, devenv, `nix/fast-build.nix`) turns on
everything. The job summary of `changes` names the file that turned each
lane on.

On pull requests `ctl`, `ui`, `iso`, `install`, `discovery`, `images`,
`mail` read narrowed trigger lists. Those lanes run in full on pushes to
`main`, on tags, on merge groups, on the weekly run, on a manual run, and
on a pull request labelled `ci: full`.

A skipped job is grey, not red. The `result` job at the end of the run
passes when every job that ran passed, so it is the one check worth
requiring on `main`.

Matrices are sharded to keep the job count low: `clippy` runs 3 shards
for the twelve crates, `test` runs 3 shards, `clippy-wasm` runs 1 job.
A backend source pull request runs 10 runner jobs; a `ci: full` pull
request runs 27.

Everything runs on pushes to `main`, on tags, on merge groups, on the
weekly run, on a manual run from the Actions tab, and on a pull request
labelled `ci: full`. The label is read when the job runs, so add it and
re-run the workflow.

To see what a change would run before pushing it:

```sh
git diff --name-only origin/main... | bun .github/scripts/ci-changes.ts
```

When a new file is read by a job outside its lane (a `build.rs` reading the
web UI, a VM test reading a Rust file), add it to that lane in the script.

Beside `ci.yml`, `dependency-hashes.yml` keeps the Nix hashes of the lock
files current. On a pull request from a branch of this repository that
changes `Cargo.lock` or `bun.lock`, Dependabot's included, it runs
`.github/scripts/fix-hashes.py`, which fetches a changed `bun.lock`, or a Git
crate at a new commit, with a placeholder hash so no cache holds a result for
it, and pushes the real hashes back to the branch as one commit. It runs as `pull_request_target`, so a
Dependabot branch gets a token that can push, and for the same reason it
never takes a fork's branch. With the `LOCKFILE_UPDATE_TOKEN` secret its
push starts CI on the branch like any other; without it the job starts
`ci.yml` itself. The daily `lockfile-updates.yml` runs the same script
before it opens its pull request. Run it by hand from the Actions tab with a
branch name, and tick `all` to check every lock file.

A pull request can still put a stale hash on `main`: it was merged while
its run waited for a runner, or the lock file changed in the merge. So the
same workflow also runs on every push to `main` that touches a lock file,
checks the lock files changed in the last five merges, and when one is stale
opens a pull request from a `bot/dependency-hashes-<sha>` branch with the fix
and closes any older one it made. It never pushes to `main`, which takes
signed commits only.

`lockfile-updates.yml` refreshes every lock file each day at 04:17 UTC: Nix
(`flake.lock`), devenv, Cargo, Bun and Foundry (`edge/contracts/foundry.lock`).
npm packages have to be three days old, as for Dependabot. It writes the next
minor version into the tree with the refresh (`.github/scripts/next-minor.ts`),
runs the Git hooks on the result, without the VM tests, and pushes it straight
to `main` with `[skip ci]`. When a check fails, OpenCode on its free tier changes
the code that uses the newer libraries, as a commit of its own, and the hooks run
again. It gets two tries. The web UI's browser check, 85 minutes long, runs only
once all others pass, so that both tries fit into GitHub's six hours for a job.
`.github/scripts/refresh-fix.ts` keeps it off the
workflows, the hooks, the gates and the lock files, and refuses a change that
drops or skips a test. If the hooks still fail, nothing is pushed that day.
Started by hand with `push` off, the workflow runs all of this and pushes
nothing. A new package manager needs its line in that workflow, and a new
Foundry library its repository in `.github/scripts/foundry-lock.ts`.

`minor-release.yml` releases that version by starting `release.yml`, once a
week from Monday 00:00 UTC on. The refreshes between two releases share one
version. While the release of the week is still to come, the refresh is pushed
without `[skip ci]`, because only a commit that passed CI on `main` is released. It waits until the newest finished CI run on `main` is green as a whole, advisory
jobs included, and the release before it is complete, with every file, so a
release that could not go out on Monday follows later in the week. Run it
by hand from the Actions tab to read what the next release waits for, or
locally:

```sh
GITHUB_REPOSITORY=dasmatus/losos bun .github/scripts/minor-release.ts --check
```

`stale-branches.yml` deletes stale branches every Sunday:
any branch whose last commit is older than 30 days (the `STALE_BRANCH_DAYS`
repository variable overrides it), except the default branch, `gh-pages`,
`release/*`, the release channels `channel/*`, `app-repos` (the site's app
downloads), `t3/deploy-edge-gateway-render` (Render deploys the demo edge from
it), and branches that are the head or base of an open pull request.
Each deletion applies only while the branch still has the tip the run checked,
so a branch pushed to during the run is kept. The job summary lists the deleted
branches, with the
`git push origin <hash>:refs/heads/<branch>` line that restores each one. Run
it by hand from the Actions tab for a dry run.

`failed-runs.yml` deletes unsuccessful workflow runs every day: any completed
run that ended in failure, cancelled, timed out or failed to start, unless its
commit is the tip of a branch or the head of an open pull request, so a failing
`main` or a failing PR keeps the run that says why. One pass deletes at
most 800 (`GITHUB_TOKEN` has 1000 calls an hour) and the next day's run deletes
the rest. A deleted run's logs and artifacts cannot be recovered; the job summary
lists each one. Run it by hand from the Actions tab for a dry run, or untick
`dry_run` to delete the runs immediately.

## Release channels

Boxes follow `channel/weekly` by default. The owner can pick `channel/daily`,
`channel/monthly` or, as "Every change", `main` (`losos.updates.channel`). `channels.yml` moves them and `.github/scripts/channels.py` contains
the logic; its header describes this section in more detail, and the handbook's
Administration page is for the owner.

- **Cuts**, at 00:17 UTC: daily every night, weekly on Mondays, monthly on
  the 1st. A cut takes the newest `main` commit whose `ci` run passed with
  `publish-switches` among its jobs. It fast-forwards the channel, or, when the
  channel carries a hotfix, makes a merge commit with main's tree. Run one by
  hand from the Actions tab (`task: cut`, `channels: all` to move every
  channel now).
- **Hotfixes.** Label a pull request `hotfix`, before or after the merge.
  The bot cherry-picks its commit on `main` onto every channel that lacks it,
  as `hotfix/<channel>/<number>`, and dispatches `ci` there. When that run
  passes, cache upload included, the channel fast-forwards to it (on the
  run's completion, or in the hourly pass). A failed run or a cherry-pick
  that does not apply is a comment on the pull request; for the latter, open
  a pull request against the channel branch by hand.
- Everything is written through the API, so the commits are signed and only
  fast-forward. `history-scrub.yml` rewrites channel branches like any
  other; boxes copy trees, so a rewrite changes nothing for them.
- `test_channels.py` runs the bot against a fake GitHub over a real
  repository (CI's `bots` job, `test-bots` in devenv).

## Merging

Local hooks (`nix/hooks`, see [Development](development.md#git-hooks)) can
be skipped with `--no-verify`, and a pull request can be merged while its
run is still going. What enforces the checks is a ruleset on `main`, set once
under Settings, Rules, Rulesets, New branch ruleset:

- Target: the default branch. Enforcement: Active.
- Require status checks to pass: the check
  `result: every job this change needs passed`, with "Require branches to
  be up to date before merging" ticked. The `result` job sums up the run,
  so one required check covers every lane, skipped ones included, and the
  up-to-date rule makes a pull request run against the `main` it is merged into.
  The Rust gates block: a failed or cancelled `test` (cargo test),
  `clippy` (`cargo losos-rules --clippy`, and cargo fmt --check on pull
  requests) or `clippy-wasm` makes `result` fail. A pull request run that
  GitHub cancelled because a newer push superseded it does not run
  `result` at all (`if: always() && !cancelled()`), so it does not leave a
  failed required check. Every other lane is reported as a warning only,
  and the screenshot and handbook lanes run with
  `continue-on-error: true`.
  Two pull requests that each pass alone can still break `main` together
  (one removes an option, the other adds a test that sets it), and only a
  run on the merged tree sees that.
- Block force pushes and Restrict deletions.
- Bypass list: the history-scrub deploy key (Deploy keys) and GitHub
  Actions, which push to `main` themselves (the scrub). `fmt-bot` opens
  a pull request instead of pushing to `main`.

With many pull requests open, "up to date" means merging `main` into each
before it can be merged. A merge queue does that merging itself: tick "Require
merge queue" instead. `ci.yml` already runs on `merge_group`, every lane,
so the queue's runs report `result`. GitHub offers merge queues only to
repositories an organisation owns, so on a personal repository
`branch-update.yml` does the merging instead.

`branch-update.yml` merges `main` into every open pull request that is behind
it, after each history-scrub run (so after every push to
`main`), after each `ci` run and hourly. It does not update a branch while any
check on its head commit is still running, because the update would cancel that
run, and it skips drafts, forks and pull requests labelled `no-branch-update`,
such as a stack that must keep a linear history. A branch that conflicts
gets one comment per head commit. Stacked pull requests are visited
bottom up and get the branch below merged in, not `main`. The merge is
made on GitHub's side with the subject `Merge branch '<base>'`, which the
history scrub does not change; the Update branch button's subject names the
`claude/` head, so the scrub rewrites it and restarts the branch's CI.
It merges with the `BRANCH_UPDATE_TOKEN` secret (or
`LOCKFILE_UPDATE_TOKEN`): a fine-grained token for this repository with
Contents, Pull requests and Workflows read and write and Checks read. A
`GITHUB_TOKEN` push starts no CI, so without either secret the bot only
reports. Run it by hand from the Actions tab for a dry run.

`merge-conflicts.yml` takes the branches `branch-update.yml` leaves with a
conflict comment. After each history-scrub run, hourly, or by hand for one
pull request, it merges the base into each conflicting branch of this
repository and lets OpenCode resolve the conflicted files on its free
tier, with no account or key. OpenCode gets the tree only: no token in its
environment, read and edit tools but no shell or web
(`.github/actions/opencode`, shared by every workflow that uses OpenCode). `bun.lock` and `Cargo.lock` are
not given to it: the base's copy is regenerated from the merged manifests
and `fix-hashes.py` refreshes the Nix hashes. Nothing is pushed unless no
conflict marker is left, nothing either side added was lost
(`merge-conflicts-keep.ts`), and no other file changed. The merge is pushed as
`Merge branch '<base>'` with `LOCKFILE_UPDATE_TOKEN`, so CI runs, and a
comment names the files OpenCode wrote, for the reviewer. The label
`no-conflict-bot` makes it skip a pull request.

`known-flaws.yml` looks each morning for known security flaws in what a box
and an edge gateway run. It reads the packages from the two systems'
derivations without building them, and the flaws of the last 119 days from the
NVD. A flaw counts with a CVSS score of 7 or more, or once attacks with it have
been seen. Each package with one gets an issue listing its flaws, their
scores and the nixpkgs pull requests that name them or update the package. The
issue is updated daily and closes when nothing is left. Only versions are
compared, so read whether LosOS uses the part with the flaw. If it does not, or
something already stops it, put the flaw and the reason in
`nix/accepted-flaws.json`. Rust crates and npm packages are left to Dependabot,
and downloaded container images are not checked.
`bun .github/scripts/known-flaws/known-flaws.ts` prints the list without
touching an issue.

`opencode-issues.yml` has OpenCode fix issues. Every hour, and after
`package-freshness.yml`, it takes up to two of these:

- a report this repository's workflows filed: a package behind upstream, or a
  Nix build that failed on `main` or a tag;
- an issue a maintainer wrote and labelled `opencode`.

Anyone can open an issue here, so nobody else's issue is read, even with the
label, and comments never are. OpenCode changes a checkout of `main`, and
`fix.sh` runs the code rules, `nix/check-flake.ts` and the builds the change
needs; what fails goes back to OpenCode, three tries in all. Both run as an account of their own on the runner
(`.github/scripts/opencode/guest.sh`), since a job on `main` may write the
build cache that `main` reads. That job's token only reads. A second job, which runs none of the changed code, pushes
`bot/issue-<issue>-<run>` with `LOCKFILE_UPDATE_TOKEN` and opens the pull
request. It refuses a change to a workflow, a gate, a lock file or the agents'
instructions, and one that sets up an SSH server
(`.github/scripts/opencode/patch-guard.ts`). A comment on the
issue says what came of it, and the issue is not taken again until the report
names other releases. To have one taken again, run the workflow by hand with
its number; with `publish` off it only tries.

`opencode-babysit.yml` has another OpenCode look after those pull requests.
When a check fails that is green on `main`, or a maintainer leaves a review,
it works on the branch the same way and pushes, five rounds at most. Conflicts
and branches that fell behind stay with the two bots above. The label
`no-opencode` keeps both off an issue or a pull request. Neither merges
anything.

`dependency-hashes.yml` and `channels.yml` start on `pull_request_target`,
which GitHub blocks on public repositories until the owner allows it in
the repository's Actions event policy (Settings, Actions, General).

A run on `main` that has started is never cancelled by a newer push
(`concurrency` in `ci.yml`). Only one more can wait behind it, and a newer
merge takes that place, so the merges made during a run are tested together
by the next one. The merges in between show as cancelled. On a pull request a
newer push cancels the run before it, and `merged-runs.yml` cancels what still
runs once the pull request is closed. The site's deploy (`handbook.yml`) keeps its
place in the queue the same way: a newer push waits behind it, and only the
newest waiting push is kept.

## Releases

Run the *Release* workflow. It makes a draft release and the tag, the builds
put their files on the draft, and `publish-release.yml` publishes it once
every file is there and matches its checksum. From v1.0.0 on GitHub then locks
the files and the tag. `.github/RELEASING.md` has the steps.

Every version of LosOS is the one in `nix/version.nix`, and *Release* makes
no tag that differs from it. The boot menus, the boot pictures, os-release,
the console banners and `losos --version` show it. Our Nix packages take it
from `nix/release.nix`, and the `package.json` files name no version;
`nix/check-versions.ts` fails on one written by hand. Every crate has the
same version: each inherits it from `[workspace.package]` in the root
`Cargo.toml`, `Cargo.lock` repeats it, and `tauri.conf.json` gives it to the
LosOS app. `nix/check-crates.ts` fails when one of them differs or a crate
names a version of its own. `bun .github/scripts/stamp-version.ts v1.1.0`
moves all of these files to a new version. A tag made by hand can still be
ahead of them, so CI catches up:

- `version.yml` opens a pull request that moves these files to the
  newest `v*` tag when a tag is pushed, and again on any push to main that
  finds the file behind. The branch is `bot/version-<tag>`, auto-merge merges
  it once main's ruleset is satisfied (`result`, CodeQL), and a newer tag's
  pull request closes an older one. Installed boxes build from their release
  channel, so they show the new version once the channel takes that merge.
  A file already ahead of every tag is not changed. A commit straight onto
  main cannot carry the status check and the CodeQL result the ruleset asks
  for, which is why the bot does not commit there.
  `.github/scripts/sync-version.ts --dry-run` shows the change it would open.
- Each job that builds something a release ships writes the tag over the
  files first (`.github/actions/stamp-release`), so what is published for the
  tag names it. The jobs before the release job do it as well, because the
  release job imports what they built and would otherwise build it again. A
  tag older than the shared version keeps its crates as they were.
  Each release therefore rebuilds every crate once.
- `desktop-pin.yml` opens a pull request on LosOS Desktop
  (`losos-project/desktop`, or the repository the `DESKTOP_REPOSITORY`
  variable names) that moves its pin of this repository,
  `nixos/pkgs/losos-pin.nix`, to the tag. The desktop builds `losos` from
  that commit and boots a box from it beside the desktop in its
  `losos-box` VM test, so the pull request's CI fails when a change here breaks
  the desktop. `.github/scripts/desktop-pin.ts TAG
  DIR` rewrites the file in a checkout of the desktop, hashes included.
  Opening the pull request needs the `DESKTOP_PIN_TOKEN` secret, a
  fine-grained token for the desktop repository with Contents and Pull
  requests read and write; without it the job puts the file in its
  summary. Release candidates are left out; *Run workflow* takes any tag.
- `appimage.yml` builds the LosOS app for Linux as one AppImage in a
  Debian 12 container (`admin-ui/app/scripts/linux-appimage.sh`), whose
  WebKitGTK it carries and first tests in full screen
  (`admin-ui/app/src-tauri/tests/full_screen.rs`), puts
  the terminal client `.#losos-static` in it for the app to install,
  starts it in bare containers of five distributions
  (`.github/scripts/appimage-smoke.sh`) and, on a tag, attaches it the
  same way as the files below.
- `desktop-release.yml` and `mobile-release.yml` build the LosOS app for
  Windows, macOS, Android and iOS and attach each file with its
  `.sha256` to the tag's release (`.github/scripts/attach-release-asset.sh`).
  They attach to it while it is a draft, or to a release from before v1.0.0
  that was published without immutability. An immutable release takes no
  new assets, so they fail on one. *Run workflow* with the tag builds and
  attaches again.
- `cli-release.yml` builds the terminal client (`.#losos-static`) with the
  tag stamped in and attaches it the same way, as
  `losos-linux-x86_64-<tag>` with its `.sha256`.
- `edge-installer.yml` builds the installer of the edge gateway
  (`.#losos-edge-iso`, `nix/edge-installer/`), signs its UEFI loader with
  `SECURE_BOOT_DB_KEY` and attaches it the same way, as
  `losos-edge-gateway-installer-<tag>.iso` with its `.sha256`. It fails where
  the key is missing. For an older tag it applies
  `.github/release-fixes/<tag>/` first. *Run workflow* with `dry_run` only
  builds.

Each of these jobs runs `actions/attest` on its file before attaching it, so
GitHub holds a signed record of the workflow and commit that built it. The
release job attests its media, the GHCR packages and the demo disk's container
image in one step, and `publish-tool` attests what it pushes to GHCR. The job
needs `id-token: write` and `attestations: write`. If the attestation fails,
the file is not attached and the release stays a draft: re-run the job. A
`dry_run` makes none. A new workflow that attaches a file to a release has to
attest it too. Check a file with
`gh attestation verify FILE --repo dasmatus/losos`. A build started by hand
for an older tag names `main` and its commit, not the tag. The paths of the
Nix cache have no attestation; Nix checks their own signatures.

The release job:

1. writes the tag into the version files, then builds the installer ISO
   and the demo QCOW2,
2. signs the ISO's UEFI loader in place with the `SECURE_BOOT_DB_KEY`
   secret (`losos-sign-iso`) and signs `SHA256SUMS` with the same key. If
   the secret is missing or signing fails, the job still attaches its files:
   the ISO is the unsigned build, the run carries a warning, and the
   release notes say *Not signed* and why. A draft without `SHA256SUMS.sig`
   is not published; fix the signing and re-run the job,
3. attaches the ISO, its `.sha256`, `SHA256SUMS`, `SHA256SUMS.sig` and the
   certificate (`.pem` and `.cer`) to the draft release,
4. pushes both media to GHCR, since the QCOW2 is over GitHub's 2 GiB asset
   limit.

Both ISO builds, the release job's and the `iso` job's, run `--impure`
with the `LOSOS_ABRT_VAR` repository variable in their environment. It holds
the client ID of the GitHub App that problem reports sign in with, and it
is never written in the tree. `flake.nix` reads it into the medium's
`losos.report.clientId`, and the installer unit gets it as the systemd
credential `report-client-id`. The installer passes it to the box it installs,
and on first boot the box seals it into `/etc/credstore.encrypted`. A medium
built without the variable, such as a local build or a fork's pull request,
offers no report.

The `iso` job on main does the same signing before its boot tests. OVMF with
Microsoft's keys must refuse the medium, and the same OVMF store with the
committed certificate added beside Microsoft's must boot it (`nix/tests/iso-boot.py --firmware
uefi-sb-ms|uefi-sb`). A fork's pull request has no key, so it boots unsigned
and skips the test with the enrolled certificate, and so does a run where
signing failed. The key is made once on the owner's machine with
`docs/provisioning/secure-boot/keygen.ts`.

Your release notes are kept. The download section goes between two marker
comments, and a re-run replaces only that section.

### Media for a tag that has none

A release whose tag run failed can get its media later. Open Actions, pick
the `ci` workflow, choose *Run workflow* on `main`, and fill in
`release_tags`: either `missing`, for every published release without an
installer ISO, or the tags themselves, separated by spaces (`v0.1.7
v0.1.8`). Each tag is built from its own tree, the same way a tag push
builds it, two at a time, and its media are attached to the existing
release. An immutable release refuses them. The release's title and your
notes stay as they are. Tags from
before the edge gateway image (v0.1.6 and older) cannot build the media
and are skipped with a notice.

A tag that does not build as tagged cannot get media that way. Once the
break is fixed on `main`, put that fix as a patch in
`.github/release-fixes/<tag>/` (`git format-patch -1 <commit>`) and run
the workflow for the tag. The patches are applied over the tag's tree
before the build, the tag itself stays where it is, and the run notes
each patch it used. Only fixes that are on `main` belong there: an
installed box rebuilds from its release channel, not from the tag. v0.1.9 is built
this way, with the Stripe gate fix from `main` that makes
`losos-registrar` compile.

## Binary cache

CI publishes signed Nix store paths as OCI artifacts at
`ghcr.io/dasmatus/losos/nix-cache`. The hosted cache proxy,
`losos-ghcr-cache` from
[losos-project/common](https://github.com/losos-project/common/tree/main/crates/ghcr-cache),
deployed on Render from
`render.yaml` at the repo root (image: `tools/ghcr-cache/Dockerfile`),
serves them at `https://proxy.losos.dasmat.us`. Developers and CI
substitute from there, so no proxy has to run on a developer machine;
the appliance and installer run the same binary (`modules/cache.nix`)
for offline installs. `https://losos.dasmat.us/proxy` redirects to the
Render instance (see "The /proxy redirect" below).

The publisher stores one OCI artifact per Nix store path at
`ghcr.io/dasmatus/losos/nix-cache:<store-hash>`. The hosted proxy and
the appliance's local copy pull these artifacts directly from GHCR; no
oras or Python is needed for Nix substitutions.

Setup:

1. Run `nix key generate-secret --key-name losos-1` once.
2. Store the secret half as repository secret `NIX_CACHE_SIGNING_KEY`.
3. Make the `losos/nix-cache` GHCR package public after CI creates it.
4. Keep the public half in `modules/options.nix` as
   `losos.cache.trustedPublicKeys`. It must match the signing secret or Nix
   will reject the signatures and fall back to building from source.

The `setup-nix` action trusts the hosted Render proxy in
`/etc/nix/nix.conf`, with `fallback = true`, so a job builds a path itself
when the proxy is down. The installer ISO and installed appliance run the
same service from their system configuration, on loopback. Wherever it
runs, it stores nothing:

- For a narinfo it reads the path's manifest and narinfo from GHCR, never
  the NAR, and rewrites only the unsigned `URL` field. Nix still verifies
  the signed store path, NAR hash and references. A path GHCR does not have
  is a 404, which Nix takes as final. When GHCR does not answer, the proxy
  says 503 and Nix asks again.
- For a NAR the hosted proxy (`LOSOS_GHCR_CACHE_REDIRECT=1`) answers with a
  redirect to GHCR's storage, signed for a few minutes. Nix downloads from
  there, so no download passes through Render's 0.1 of a CPU. On a box the
  proxy streams the NAR, because the box's nginx keeps the copy.

`nix-cache-info` says `Priority: 45`. `cache.nixos.org` says 40, and Nix
asks the lowest number first, so the proxy is asked only for what
`cache.nixos.org` does not have. `/stats` shows how many of those paths it
had. For a path it does not hold, the proxy asks `cache.nixos.org` once in the
background: a path that is there gets a count of its own, and only a path that
neither cache has counts as missing. When `cache.nixos.org` does not answer,
the path counts as missing. A registry that did not answer is counted apart.
The page is React with the web UI's components
(`admin-ui/app/src/cache-stats/`). `bun run build:cache-stats` builds it into a
folder, and the proxy reads that folder (`LOSOS_GHCR_CACHE_PAGE`) once when it
starts. It reads its numbers from `/stats.json`. The separate `LOSOS_PROXY_URL` deployment is still used by
non-cache features such as update downloads, but it is not part of the
binary-cache path.

The proxy keeps its totals in Render's Key Value and copies them once an hour
to a Neon database, because the free Key Value is in memory only. A second
Neon database lists what each release installs, with the narinfo of every
path GHCR holds. The proxy reads the three newest releases when it starts, so
it finds their paths without asking GHCR, and looks up every other path as
before. The files stay on GHCR. `publish-system.yml` writes the list on a tag.
To list a release again, run that workflow on `main` with `release` set to its
tag. The same database has a table of the paths the proxy looked up itself,
`losos_ghcr_cache_seen`. The proxy fills it as they are asked for and reads it
when it starts.

The proxy asks GHCR for the signed link of a NAR as soon as it has served the
narinfo, so the download does not wait for it. When no link is at hand, it
sends the download to a Neon bucket if the NAR is there. The bucket holds the
small NARs asked for most: the proxy counts the downloads of each hash and
copies those NARs in the background. It sends at most 4,000 MB a month from
the bucket, because the free plan ends at 5 GB. The bucket is in Frankfurt and
GitHub's runners are in North America, so a link comes first. Every minute the
proxy also copies its keys in the Key Value to the bucket (`clone/`).

The addresses hold passwords, so they are entered by hand:

| Address of | On Render | In GitHub |
| ---------- | --------- | --------- |
| `losos-cache-stats` | `LOSOS_GHCR_CACHE_POSTGRES_URL` | not needed |
| `losos-release-list` | `LOSOS_GHCR_CACHE_LIST_URL` | secret `NIX_CACHE_LIST_URL` |
| `losos-cache-nars` (the bucket) | `LOSOS_GHCR_CACHE_BUCKET_URL` | not needed |

`publish-system.yml` (the `rust-binaries` environment) builds the whole
`#install` toplevel on every push to `main` and tag, and publishes its full
runtime closure the same way. That is the cache an install substitutes from:
the eight `publish-cache` packages are a subset of it, while the paths only
the system has (the hardening-config kernel and its modules, the initrd,
the generated unit and config derivations) are in no other cache, so
without this workflow a fresh install compiles them on the target machine.
That closure is the default system's, and a program behind a switch is not in
it: `losos-hivemind` and `losos-volumes` come with the mesh, `pm` with sharing.
So `publish-switches` in `ci.yml` publishes the systems of
`nix/every-switch.nix` too, in which every switch of the settings pages is on.
It reads the switches from the option document, so a new one needs no entry
there; one that cannot be on beside the others is named with its reason. Then
`nix/check-cached.ts` asks the cache about those systems as a box with an empty
store would, and fails on each program the cache does not have. A channel does
not move to a commit whose `publish-switches` failed. To see what a box would
still compile at the commit you are on, run `bun nix/check-cached.ts --once`.

`publish-system.yml`'s `inputs` jobs publish what CI builds with, through each package's
`inputDerivation`, which refers to everything the package is built from: the
vendored crates and Rust toolchains of `losos-ctl` and the two static
binaries, the shell of `nix develop .#ci`, and the browsers and models of the
page tests. No built package refers to those, so without the jobs one pull
request looks up about 700 crates several times and is told each time that
the cache does not have them. They publish the installer medium's system and
initrd the same way.
A weekly scheduled run backfills the closure if a push run was cancelled
before it published. What still builds on the box is only what depends on
the box: the derivations carrying its `install-target.nix` and
`overrides.nix`. The weekly `cache-cleanup` keeps 30,000 `nix-cache`
versions for the same reason: one closure is ~3,500 paths, still-live paths
keep their first-push version date because the publisher skips tags GHCR
already has, and a smaller window deletes the current closure's
dependencies (pushed first) while keeping its top-level paths.
Every job reports what it got from the cache. `setup-nix` puts a `nix` shim
on `PATH` that counts nix's own `copying path '…' from '<url>'` and
`building '…'` lines per invocation. It writes a **Nix binary cache use**
table to the job's step summary, one row per nix command that copied or
built anything, with paths from the LosOS cache, from `cache.nixos.org`,
from elsewhere, and built on the runner. It also prints one `LosOS cache: …`
line in the job log right after the command. A row with the LosOS column at
0 and a non-zero "built here" means this project's own paths were compiled
although an earlier run should have pushed them. A job that only evaluates
adds no row. The shim changes neither nix's output nor its exit status.

Check `<proxy-url>/nix-cache-info` and `nix copy --from <proxy-url>
<store-path>` before relying on it. An unreachable cache is not fatal. The
appliance waits 5 s and falls back to `cache.nixos.org` and building. Never
put the secret key in the flake or on an appliance.

### The /proxy redirect

The GitHub Pages site that serves the handbook carries
`https://losos.dasmat.us/proxy` as a redirect stub to the hosted proxy on
Render. Pages runs no code, so it cannot proxy Nix's per-path requests;
machines therefore substitute from `https://proxy.losos.dasmat.us`
directly (that is the URL in `flake.nix`'s `nixConfig` and in CI's
`setup-nix`), and the stub is what a browser or a link to `/proxy` lands
on. The `handbook` workflow writes the stub on every deploy; beside it,
`/proxy/updates/` still serves the static copy of the update channel.

The appliance's `losos.cache.substituters` still names only its local
`http://127.0.0.1:8787` service, which pulls from GHCR itself: an install
must work with no hosted dependency. The repository's Pages source must
be "GitHub Actions" (Settings, Pages), as for the handbook.

### The flake configuration prompt

`flake.nix` carries the cache in its `nixConfig`, and Nix asks y/N for each of
those settings the first time it evaluates the flake — defaulting to no, which
drops the substituter and builds the install closure from source. The appliance
and the installer medium answer it in advance with `accept-flake-config =
true` (modules/cache.nix), which also makes the flake's settings apply to every
user, including those Nix would otherwise answer with "ignoring untrusted flake
configuration setting". `trusted-substituters` names the same proxy so an
unprivileged user may also pass it explicitly; `trusted-users` is left at
`root`, which is equivalent to root access.

## The dev-machine tool

A gateway's owner and an operator ([gateway runbook](./provisioning/edge-identity/README.md))
run `losos-registrar passport` and `provision` on their own computer, which
has no Nix store. `.#losos-registrar-static` is the same crate linked statically
against musl. The `registrar-and-ui` job builds it and the `publish-tool` job
pushes it to GHCR as the OCI artifact
`ghcr.io/dasmatus/losos/images:<channel>-x86_64`, one layer per file:
`losos-registrar`, `losos` (the terminal client, `.#losos-static`, built
the same way by the `tui` job), its `install.mjs` (the bundle CI builds from
`admin-ui/tui/install.ts` with `bun build --target=node`), `aria2c`
(`.#aria2-static`), which the Bash demo scripts in `nix/demo` fetch on a
machine without one, and `SHA256SUMS` over all four. That is the layout the proxy's
`/updates/<channel>/<arch>/<file>` route serves. It picks the layer whose
title is the file name and redirects to GHCR's storage, except `SHA256SUMS`,
which it serves inline. LosOS Desktop's sysupdate reads the same route. The
channel is `main` for a push to main, the tag for a release (which also moves
`stable`), and a cleaned-up branch name for a manual run elsewhere. Pull
requests never publish.

[The runbook for gateway operators](./provisioning/edge-identity/README.md#getting-the-tool)
has the commands that fetch it with aria2.
They need no sign-in and no proxy. The job's step summary carries the
artifact reference, the URL and the sum.

`cli-release.yml` puts the terminal client on each tag's GitHub release:
`losos-linux-x86_64-<tag>`, its `.sha256` and the `.sha256.sig` that signs
it. [The release key's page](./provisioning/release-key/README.md)
says how the key is made and what checks it.

## Edge market

### USDC networks

An edge settles USDC on the networks listed under
`losos.edge.market.usdc.networks`, all live or all test. They set the
market's mode (see below):

```nix
losos.edge.market.currency = "usd"; # prices are USDC cents
losos.edge.market.usdc = {
  enable = true;
  networks = {
    base = { pay = "0x…"; treasury = "0x…"; };          # LososEscrow, fee address
    arbitrum = { pay = "0x…"; treasury = "0x…"; };
    optimism = { pay = "0x…"; treasury = "0x…"; };
    solana = { treasury = "<base58 owner>"; };          # no contract on Solana
  };
  ensRpcUrlSealed = "/var/secrets/losos-ens-rpc.cred";  # optional
};
```

The names are `base`, `arbitrum`, `optimism` and `solana`. For a test edge
they are `base-sepolia`, `arbitrum-sepolia`, `optimism-sepolia` and
`solana-devnet`. Each EVM network needs its own
`LososEscrow` deployment (`edge/contracts/`), with the same treasury and the
releaser key's address. Deploying it from a fresh key at nonce 0 gives it the
same address on every chain. On Solana the treasury is the owner of
the USDC account that takes the fee, and there is no contract. The buyer's
transaction makes both transfers itself. `genesisHash` overrides the genesis a
test Solana network must report, for a local validator.

Every network has an RPC endpoint sealed as `usdc-rpc-<network>` to
`/var/secrets/losos-usdc-rpc-<network>.cred` (`rpcUrlSealed`), read by the
registrar with `LoadCredentialEncrypted=` like the Claude key. The USDC
credentials do not go through the Actions workflow. Seal each endpoint from
the operator's machine with the terminal client (`docs/edge-terminal.md`),
which reads the URL without echoing it:

```sh
losos edge secret set usdc-rpc-base      # https://base-mainnet.g.alchemy.com/v2/KEY
losos edge secret set usdc-rpc-solana    # https://mainnet.helius-rpc.com/?api-key=KEY
losos edge secret list
```

Payments on an EVM network wait in the escrow until the registrar releases
them to the seller and the treasury, or refunds them to the buyer, with the
releaser key. The edge makes that key itself, so it never exists anywhere
else:

```sh
losos edge escrow releaser --new    # prints the address, never the key
losos edge escrow releaser          # the address, its ETH and whether each escrow takes it
```

The registrar generates the key with the system's CSPRNG, pipes it to
`losos-seal-credential` on stdin as `usdc-releaser-key`
(`/var/secrets/losos-usdc-releaser-key.cred`, `releaserKeySealed`) and
answers only the address. `losos edge secret set usdc-releaser-key` is
refused for that reason. Deploy each `LososEscrow` with that address as the
releaser, then send it a little ETH on every EVM network for gas. The key
can do nothing but release a deposit to the seller and treasury recorded at
payment, or refund it to the payer. `--new` refuses while a key is sealed;
`--replace` makes another, after which the treasury calls
`setReleaser(<new address>)` on every escrow. The registrar refuses to
confirm payments while an escrow's `releaser()` is another address, and the
second command shows which ones still do.

`ens-rpc` (`losos edge secret set ens-rpc`) names an Ethereum mainnet
endpoint (Sepolia for a test edge). With it, the admin pages show ENS names and take them when
sending USDC; without it, they do neither. The registrar checks its chain id
before the first lookup and forwards only `eth_call`, `eth_chainId` and
`eth_blockNumber` to it.

The registrar starts with any of these still unsealed (the unit falls back
to a placeholder, which reads as "not configured"), so the terminal can
reach it to seal them; until they are, the market answers 503 for USDC. Plain `http` is accepted only for a node
on the edge's own loopback, such as `http://127.0.0.1:8545`.

### Buying USDC with euros at Binance

The wallet's euro purchase is Binance Connect's hosted on-ramp, and the edge
is the Binance partner (`edge/registrar/src/onramp.rs`). It needs USDC on
`base` (live) and a partner account, which Binance's Pay Onchain team opens
on request. Binance has no sandbox; a new partner starts on Binance's QA
environment. Binance asks for:

- the partner's RSA public key. Make the pair on the operator's machine,
  2048 bits or more: `openssl genpkey -algorithm RSA -pkeyopt
  rsa_keygen_bits:2048 -out binance-connect.pem`, then `openssl pkey -in
  binance-connect.pem -pubout`. The registrar signs with ring, which takes
  no key under 2048 bits;
- the edge's public IP addresses, for Binance's allowlist;
- the notification URL, `https://register.<publicDomain>/market/onramp/webhook`;
- an 80×80 PNG logo for its checkout.

Binance answers with the API origin, a client id, a sign access token and
its own public key for notifications. The first three and the key file are
configuration; the private key and the token are sealed:

```nix
losos.edge.market.usdc.binance = {
  enable = true;
  apiUrl = "https://…";                          # from Binance
  clientId = "…";                                # from Binance
  webhookPublicKeyFile = ./binance-webhook.pub;  # Binance's key, PEM or base64
};
```

```sh
losos edge secret set binance-connect-key < binance-connect.pem
losos edge secret set binance-connect-token
```

The key is stored in `/var/secrets/losos-binance-connect-key.cred`
(`keySealed`) and the token in `/var/secrets/losos-binance-connect-token.cred`
(`tokenSealed`); delete the PEM from the operator's machine once Binance has
the public half, or keep it offline. Until both are sealed the boxes are not
offered the purchase and the routes answer 503. Orders are stored in
`/var/lib/losos-registrar/onramp.json`, keyed by the 32-hex id the edge sends
Binance as `externalOrderId`; a box can read only its own.

### USDC and coins only

The market takes USDC, plus Bitcoin, Monero and Zcash where they are on.
There are no card payments and no payment provider account:

```nix
losos.edge.market = {
  enable = true;
  usdc.enable = true;     # required
  bitcoin.enable = true;  # optional
  monero.enable = true;   # optional
};
```

- The market's mode (the live or the test ledger) comes from its USDC
  networks, so a live edge lists the mainnet ones (`base`, `arbitrum`,
  `optimism`, `solana`).
- It needs `losos.edge.market.usdc.enable`; the build refuses the
  configuration without it.
- Prices are in US dollars (`losos.edge.market.currency = "usd"`, the
  default).

### Bitcoin orders

With USDC on, an edge can also take Bitcoin for the same orders:

```nix
losos.edge.market.bitcoin = {
  enable = true;
  chain = "main";    # the default; a test edge: "testnet4", "signet" or "regtest"
  pruneMiB = 10240;  # the default
};
```

This starts `bitcoind-losos.service`, a pruned node with RPC on
`127.0.0.1:8332` only, and passes the registrar
`--market-btc-rpc http://127.0.0.1:8332` and the node's cookie
(`/var/lib/bitcoind-losos/<chain>/.cookie`, no subdirectory on `main`). There
is nothing to seal: the cookie changes each time the node starts and the
registrar reads it on every call. The registrar makes a watch-only,
private-key-free wallet `losos-watch` on first use and imports each order's
address into it. Before it takes a seller's key or issues an address it checks
that the node's chain fits the market's mode, and refuses
otherwise. Until the node has downloaded the whole chain, payments appear late,
so let it sync before listing.

### Monero orders

With USDC on, an edge can also take Monero:

```nix
losos.edge.market.monero = {
  enable = true;
  network = "mainnet";  # the default; a test edge: "stagenet" or "testnet"
};
```

This starts `monero.service`, a pruned `monerod` with restricted RPC on
`127.0.0.1:18081` only, and `losos-monero-wallet.service`, a
`monero-wallet-rpc` on `127.0.0.1:18083` holding one view-only wallet per
seller under `/var/lib/losos-monero-wallet/wallets`. There is nothing to
seal: the wallet service writes a random `user:password` to
`/var/lib/losos-monero-wallet/rpc-login` on its first start and puts it in
its own config file, never on the command line, and the registrar reads the
same file on every call (`--market-xmr-login-file`). Before it takes a
seller's key or issues a subaddress, the registrar checks that the node's
network fits the market's mode and that the seller's address is for that
network. As with Bitcoin, let the node sync before listing.

### Zcash orders

With USDC on, an edge can also take shielded Zcash:

```nix
losos.edge.market.zcash = {
  enable = true;
  network = "mainnet";  # the default; "testnet" or "regtest" only on a test edge
  # servers = [ ... ];  # the default lists four mainnet operators
};
```

This starts nothing. The registrar gets one `--market-zec-server` per entry
of `servers` and `--market-zec-network main`, and asks those public
lightwalletd servers over gRPC (TLS checked against the webpki roots) for
compact blocks and the mempool. It decrypts them itself, so the sellers'
viewing keys stay in the market ledger on the edge. Each server must report
`chainName` `main` on a live edge or it is not asked, and a payment counts
only when servers of two operators (told apart by domain) show it in a block
of the same hash. The registrar refuses a list of fewer than two operators at
start. Before it takes a seller's key or issues an address it checks that the
network fits the market's mode, that the key is for that network,
and that two operators answer. The default servers came from
hosh.zec.rocks/zec; replace one that goes away. There is nothing to seal and
nothing to sync.

`edge/registrar/tests/zcash.rs` runs in every `cargo test`, with no node:
stand-in lightwalletd servers in the test process serve compact blocks whose
payments are real Orchard and Ironwood notes encrypted to the order's
address. One of the servers reports a forged payment.

### Platform fees on coin sales

Bitcoin, Monero and Zcash payments go whole to the seller, so the market's
fee on them is a debt in the ledger (`coin_sellers.<appliance>.fees_owed`,
with `owed_since` and `fee_credit`), settled in USDC (handbook, Market,
"Platform fees on coin sales"). One option sets the limit:

```nix
losos.edge.market.coinFeeLimit = 1000;  # the default: US$10, in cents
```

It reaches the registrar as `--market-coin-fee-limit` (0 to 100000). While a
seller owes more than that, or has owed anything for 30 days (fixed), the
edge drops coins from that seller's new orders and refuses new coin
payments. 0 stops coin payments at the first cent owed. A ledger from before
this kept no start date. The first read sets one, and the edge writes it
with the next change to the ledger.

Two things move USDC to the treasury for it, both into
`losos.edge.market.usdc.networks.<network>.treasury`:

- A USDC order of a seller who owes takes the debt on top of its fee, up to
  half the gross (the escrow's own cap). The invoice's `fee` includes it and
  `fee_offset` names it; the order keeps it as `fee_offset`. The debt drops
  when the edge's release of the deposit is mined, or when a Solana payment
  is confirmed, and never for a refund.
- `POST /market/fees/pay` (`tx`, `network`) counts a plain USDC `transfer`
  to the treasury from the seller's signed EVM payout address, read from the
  edge's own RPC endpoint after an `eth_chainId` check, with the usual
  confirmations. Each transaction counts once (`fee_payments` in the
  ledger), never for more than is owed, and a transaction that paid an order
  is refused. Solana is refused.

`edge/registrar/tests/usdc.rs` covers both paths and the pause against a
stand-in RPC. `edge/contracts/test-payment.ts` also sends a real fee transfer on
anvil and checks the registrar reads it.
