# Publishing LosOS releases

From v1.0.0 on, a published release never changes: GitHub locks its files and its tag. Every release is published by GitHub Actions. Do not publish one on the web page: it would be locked without its files.

## One-time repository setting

Right before the first release from v1.0.0 on, v1.0.0-rc.1 included, turn on GitHub's lock. Not earlier: a v0.x release published while it is on is locked too.

1. Open [repository Settings](https://github.com/dasmatus/losos/settings).
2. Find the **Releases** section.
3. Tick **Enable release immutability**.

GitHub applies the setting to every release published after it is turned on, whatever its version. Older releases stay as they are until somebody edits one, its notes included: GitHub then locks it too. A v1.0.0 or later release that GitHub did not lock is put back into a draft, and the workflow fails and says so.

## Minor releases

Every Monday the lockfile refreshes that reached `main` become the next minor release without anyone starting it: v1.0.0, v1.1.0, v1.2.0. `docs/ci-and-releases.md` says what it waits for. Its title is a random name, such as "Quiet river", and its notes are the list of merged pull requests. Both can be edited at any time. To stop these releases, disable the **Minor release** workflow under Actions.

A release that lacks a file holds back every minor release after it. Re-run its failed build, or publish it with `leave_out`.

## Publish a new version by hand

1. Open **Actions → Release → Run workflow** on the `main` branch.
2. Leave the version empty to publish the one `nix/version.nix` names, or enter a release candidate of it, such as `1.1.0-rc.1`. The workflow refuses any other version, and one that has a tag already.
3. Choose **stable** or **prerelease**, then run the workflow.
4. Edit the title and notes on the draft it makes. The title starts as a random adjective and noun from `.github/scripts/release-names/`, one no earlier release has, and the notes as the list of merged pull requests. To choose the title yourself beforehand, save a draft for the tag first: the workflow keeps it. Title and notes can also be edited after publication; files and tag cannot.

To release a version the tree does not name yet, run `bun .github/scripts/stamp-version.ts v1.1.0`, which writes it to `nix/version.nix` and every file that repeats it, and merge that first.

The workflow makes the draft, then an annotated tag at the current `main` commit, or at the older one given as `commit`. The history scrub must have passed on that commit or a later one of `main`; merges made meanwhile do not stop the release of an older commit. It pushes the tag with the `HISTORY_SCRUB_DEPLOY_KEY` deploy key, because GitHub starts no workflows for a tag pushed with a workflow's own token. The tag starts the box's installer, the edge gateway's, the apps and the terminal client, and each puts its files on the draft.

**Publish release** runs each time one of those builds ends. It publishes the draft once every file in `.github/scripts/release-files.ts` is there, signatures included, and every file matches the checksum beside it. `GITHUB_REPOSITORY=dasmatus/losos bun .github/scripts/publish-release.ts --check v1.0.0` says what a release still lacks and changes nothing.

Every file is attested before it reaches the draft: GitHub signs which workflow and commit built it. `gh attestation verify FILE --repo dasmatus/losos` checks one.

## When a build fails

The release stays a draft. Re-run the failed job; its end starts the publication again. To go out without one of the apps, run **Publish release** by hand with the tag and `leave_out`, such as `ios`. That app can never be added to the release later.

A tag from v1.0.0 on never moves, and the history scrub leaves it where it is. A break in the tagged tree is patched for the media through `.github/release-fixes/<tag>/`, or fixed in a new version. Once a release is published, only a new version can fix it.

The installer's files wait for the ISO, `losos-ctl`, the registrar and admin UI builds, and the Rust gates (`test`, `clippy`, `clippy-wasm`). A failed Playwright run, discovery leg, eval lint, install VM, or the GitHub Pages copy of the binary cache does not hold a release back.

## Channels

The nightly channel cut (`channel/daily`, `channel/weekly`, `channel/monthly`) uses the same idea. It moves to the newest commit of `main` whose `result` check passed and whose `nix: publish built paths to GHCR` job succeeded. A red workflow whose only failures are advisory does not hold the cut. A failed rust gate, or a cache upload that did not happen, does.
