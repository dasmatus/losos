# App repositories

`.github/workflows/app-repos.yml` builds three self-hosted download locations
for the LosOS app from the files on published GitHub releases. Each build uses
the newest published release that carries its file; drafts are ignored and
prereleases count. If no release carries a file, the job prints a `::notice::`
and leaves that directory as the previous publish left it.

- Flatpak: <https://losos.dasmat.us/flatpak/losos.flatpakrepo> is the remote
  file and <https://losos.dasmat.us/flatpak/repo> is its OSTree repository. It
  uses the newest published `losos-app-linux-x86_64-<tag>.AppImage` and
  verifies its `.sha256`. The repository also mirrors
  `org.freedesktop.Platform/x86_64/26.08` from Flathub, so installing the app
  works without a Flathub remote. The build takes the AppImage's start hook from
  the checkout (`admin-ui/app/scripts/appimage-hook.sh`), and fails if that hook
  finds no GPU driver in the runtime.
- F-Droid: <https://losos.dasmat.us/fdroid/repo> lists every published
  `losos-android-<tag>.apk`, each verified against its `.sha256`.
- AltStore: <https://losos.dasmat.us/altstore/source.json> lists every
  published `losos-ios-<tag>.ipa`, built with
  `handbook/scripts/altstore-source.ts`. The existing
  <https://losos.dasmat.us/altstore.json> stays in place and holds the same
  source.

Install the Flatpak on a Linux machine:

```sh
flatpak remote-add --if-not-exists --user losos https://losos.dasmat.us/flatpak/losos.flatpakrepo
flatpak install --user losos us.dasmat.losos.companion
```

On Android, the F-Droid repository is published only by a signed build. Add it
with its fingerprint from <https://losos.dasmat.us/fdroid/repo/fingerprint.txt>
or the equivalent
`https://losos.dasmat.us/fdroid/repo?fingerprint=<fingerprint>` link. On iPhone
and iPad, add <https://losos.dasmat.us/altstore/source.json> or the existing
<https://losos.dasmat.us/altstore.json> in AltStore or SideStore.

## How a publish works

The workflow runs on `release: [published]`, when the `Linux AppImage` or
`Mobile release` workflow completes for a tag push, on a daily schedule, and on
`workflow_dispatch`. The existing daily schedule refreshes the Flatpak runtime
mirror along with the rest of the repositories. Its weekly counterpart,
`.github/workflows/flatpak-runtime-updates.yml`, runs every Monday, checks
Flathub for a newer stable non-EOL `org.freedesktop.Platform` x86_64 branch and
opens a pull request bumping `packaging/app-repos/flatpak/runtime-version` and
every reference to the old version when one exists. It does not downgrade or
propose an EOL branch. The publish workflow has four build/test jobs and one
publish job:

- `test` runs `bun test packaging/app-repos/scripts`.
- `flatpak` builds a Flatpak from the AppImage and the runner's `secret-tool`
  (the runtime has none, and the app keeps its tokens through it), mirrors the
  Flathub runtime into its repository, signs its commits and summary when the signing key
  exists, and writes `flatpak/repo/` and `flatpak/losos.flatpakrepo`.
- `fdroid` runs `fdroid update` over the APKs and writes `fdroid/repo/`. When
  the signing secrets are absent it still downloads, verifies and builds the
  repository with the LosOS app icons to check the build, but marks it not
  produced so nothing unsigned is published.
- `altstore` writes `altstore/source.json`.
- `publish` reads each job's `status.json`. A produced directory replaces the
  same directory on the orphan branch `app-repos`; a skipped job leaves the
  previous directory alone. It commits with a normal push and never rewrites
  the branch. When nothing changed it skips the commit. After a push it
  dispatches `handbook.yml` on `main`.

`handbook.yml` is still the only workflow that deploys Pages. Its build job
uses `.github/actions/app-repos-site` to fetch `app-repos` and copy `flatpak/`,
`fdroid/` and `altstore/` into `handbook/build/` before
`upload-pages-artifact`, so they appear under `/flatpak`, `/fdroid` and
`/altstore` on <https://losos.dasmat.us/>. If `app-repos` does not exist yet
the site still deploys, with a notice.

The `app-repos` branch is generated. Do not merge it into `main`; read it at
<https://github.com/dasmatus/losos/tree/app-repos>.

## One-time setup

Create three environments under Settings, Environments: `flatpak`, `fdroid`
and `altstore`. Leave their deployment branch rules unrestricted: release
builds run on tag refs, not just `main`. Add the secrets to the environment,
not to the repository, so only the job that needs one can read it.

The publish job asks for `contents: write` to push the generated branch and
`actions: write` to dispatch `handbook.yml`. If organization policy limits
workflow permissions, allow those in Settings, Actions, General, Workflow
permissions.

### `flatpak`

- `FLATPAK_GPG_PRIVATE_KEY` (required for a stable signed remote): an
  ASCII-armored secret key block, or its base64 form. The job imports it into a
  temporary `GNUPGHOME`, signs `build-export` and `build-update-repo` with its
  fingerprint, exports the public key into `losos.flatpakrepo` as `GPGKey`, and
  writes the fingerprint to `flatpak/fingerprint.txt`.
- `FLATPAK_GPG_PASSPHRASE` (optional): the passphrase for that key. It is
  loaded with `gpg-preset-passphrase` and never passed on a command line.

Generate the key once, keep an offline backup of the secret key and
passphrase, and keep the same key across releases so installed remotes keep
verifying updates.

### `fdroid`

- `FDROID_KEYSTORE_BASE64`: base64 of a JKS or PKCS12 keystore, for example
  `base64 -w0 keystore.p12`.
- `FDROID_KEYSTORE_PASSWORD`: the keystore password.
- `FDROID_KEY_ALIAS`: the signing key alias inside the keystore.
- `FDROID_KEY_PASSWORD`: that key's password.

The job decodes the keystore into its temporary directory, writes
`config.yml` under umask `077`, signs the repository index, and writes the
certificate SHA-256 fingerprint to `fdroid/repo/fingerprint.txt` and a notice
with the `?fingerprint=` URL. Without these secrets the job only checks the
build and does not publish the repository. Keep a backup of the keystore and
all passwords; a new key changes the app repository identity.

### `altstore`

No secrets are needed. The environment exists to record the job's deployments.

## The store description

`packaging/app-repos/flatpak/` holds the desktop file and the metainfo that
app stores show. Before a tag, add a `<release>` for the version to
`us.dasmat.losos.companion.metainfo.xml`, and take new screenshots when the
app looks different. Screenshots are linked by a commit, not a branch, so they
stay as they were for that version. Then check the file:

```sh
appstreamcli validate packaging/app-repos/flatpak/us.dasmat.losos.companion.metainfo.xml
```

A Flatpak may write only to `~/LosOS boxes` and Downloads. The app sees that it
is in one from `/.flatpak-info` (`admin-ui/app/src-tauri/src/sandbox.rs`), then
syncs by itself and leaves `losos` alone. `build-flatpak.sh` still gives an
AppImage from before that file the whole home folder.

The app builds from source without a network once the crates (`cargo vendor`)
and the packages of `bun.lock` are fetched. `cargo vendor` refuses a lock file
with one crate at two Git revisions, so keep each Git dependency at one
revision across the workspace.

## Without signing secrets

The workflow still completes without the `flatpak` and `fdroid` secrets. The
Flatpak repository is exported unsigned and its `.flatpakrepo` has no
`GPGKey`; it prints a `::notice::` naming the missing configuration, and the
publish job still writes it. The F-Droid job still downloads and verifies the
APKs and runs `fdroid update` with the real LosOS app icons so the build is
checked, but writes `status.json` with `produced: false` and prints a
`::notice::` and a job-summary message. The publish job then leaves the
previously published `fdroid/` directory alone, so nothing unsigned is
published. Configure the secrets in both environments before treating the
URLs as installable for other people.

If only some of the four F-Droid secrets are set, the job fails and names the
missing variables rather than silently changing from signed to unsigned.

## Related files

- `packaging/app-repos/scripts/releases.ts` selects release assets and has the
  selection tests in `releases.test.ts`.
- `packaging/app-repos/scripts/flatpakrepo.ts` and
  `packaging/app-repos/scripts/fdroid-config.ts` generate the two metadata
  files, with tests beside them.
- `packaging/app-repos/scripts/build-flatpak.sh`,
  `packaging/app-repos/scripts/mirror-flatpak-runtime.sh` and
  `packaging/app-repos/scripts/build-fdroid.sh` build and sign the repos and
  mirror the Flatpak runtime.
- `packaging/app-repos/scripts/publish-repos.ts` updates the orphan branch.
- `.github/actions/app-repos-site/action.yml` adds the repos to the handbook
  Pages artifact.
