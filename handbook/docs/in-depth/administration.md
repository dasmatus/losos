---
title: Administration
sidebar_position: 2
mdx:
  format: md
---

# Administration

## Admin UI

Open `http://<ip>/` (the address on the box's tty1 banner) or
`https://<host>.local/` from the LAN. The admin UI refuses anything
outside the LAN, including traffic through the [edge gateway](master-proxy.md).
`<host>.local` is an mDNS name. A computer that does not resolve it, typically
the host of a NAT'ed VM, uses the IP address, and every route below answers
on it the same way.

Services on the same host:

| Service          | URL                       |
| ---------------- | ------------------------- |
| Admin UI         | `<host>.local/`           |
| LosOS Cloud      | `<host>.local/cloud/`     |
| LosOS Repos        | `<host>.local/repos/`       |
| Handbook         | `<host>.local/handbook/`  |
| [Diagrams](diagrams.md) | `<host>.local/diagrams/` |

The box's IP address (the one on the tty1 banner) and its bare name work in
place of `<host>.local` everywhere, LosOS Cloud included. Use them from a
libvirt VM, which gets no mDNS name. LosOS Cloud keeps no list of trusted
names, so it answers on whichever address a request arrived on.

`losos.tls.enable` (on by default) adds HTTPS on :443 with a certificate the
box generates itself, valid for two years. Plain HTTP on :80 stays open.
Browsers do not trust the certificate until you install it. The first-run
wizard offers it for download (`/setup/losos-ca.crt`, LAN-only) and has you
compare its fingerprint with the one on the box's own screen. See [Install in
depth](install.md).

## Look

**Settings, Look** changes how the admin pages look. Everyone signed in
opens it for their own background; the widgets on it are for the people in
the look section. Nothing here is a setting in the Nix sense. lososd keeps
the widgets at `/var/lib/losos/look.json` and each person's background at
`/var/lib/losos/looks/<name>.json`, so a change takes effect the moment it
is saved, with no rebuild.

### Background

Each person picks their own, and it appears in every browser they sign in to;
nobody else's choice changes their page. Until they pick one it is *Pixels*, a
field of moving squares in the person's colour. Pick one of the three shipped
pictures instead, or upload a GIF, PNG, JPEG or WebP of up to 24 MiB. A GIF
plays, except in a browser that asks for reduced motion, which shows its first
frame. The **Veil** slider lays the page colour over the picture, from 20 % to
90 %, so text stays readable in both the light and the dark theme. *Plain*
removes the picture again. LosOS Cloud and LosOS Repos show it behind their
pages too.

The spare key belongs to no person, so with it you see and set the box's own
background. On a box that had a background before backgrounds were per person,
that one is the box's own, and the owner gets a copy of it the first time they
sign in. Removing a person removes their background.

:::note[Who can read a picture]
A person's uploaded picture is served at `/api/look/background/<name>` to that
person alone, read with their LosOS Login cookie. The box's own is served at
`/api/look/background` without a token, because a spare-key tab keeps its key
in the page and a CSS `background-image` cannot send one. Both routes are
behind the same LAN-only guard as the rest of the admin pages.
:::

### Widgets written by hand

The Overview board's gallery (**Add a widget**) has two ways to make your
own. *Build one* composes a widget from the box's readings without any code.
*Write one* takes HTML, style and script of your own, kept on the box and
listed on this pane, where you can edit and delete it.

A widget is a few files. `index.html` is where it starts; it links the rest
by name, as in `<link rel="stylesheet" href="style.css">`,
`<script src="app.js"></script>` or `<img src="dot.svg">`, and
`fetch("data.json")` reads a file of its own. A new widget starts as
`index.html`, `style.css` and `app.js`; **Add a file** adds another (`.html`,
`.css`, `.js`, `.json`, `.svg`, `.txt` or `.md`). Scripts are classic
scripts: load several with several `<script src>` tags, in order, rather
than `import` between them.

The editor completes as you type: the `losos` object and its members, the
names of the readings inside `losos.metric("`, the colour variables after
`var(--`, and the widget's own file names wherever a file is named. Press
Ctrl+Space to ask for suggestions anywhere.

A hand-written widget runs inside a sandboxed frame, an origin of its own with
no access to the admin pages, the admin token or the API. It communicates with
the box through a small `losos` object the frame provides:

| Call                           | What it gives                                                        |
| ------------------------------ | -------------------------------------------------------------------- |
| `losos.metric(name)`           | A promise of one of the box's readings, the same names the gallery's built-in widgets use (`storage.bytes`, `box.settings`, …). |
| `losos.theme`, `losos.lang`    | `light`/`dark` and the language the admin page is in.                |
| `losos.palette`                | The box's colours, also set as CSS variables (`var(--accent)` works). |
| `losos.onTheme(fn)`            | Called whenever the owner switches the theme.                         |
| `losos.resize()`               | Ask the board to re-measure the tile after a change it does not detect.     |
| `losos.files`                  | The names of the widget's files.                                      |
| `losos.file(name)`             | One of the widget's files, as text.                                   |
| `losos.asset(name)`            | One of the widget's files as a `data:` URL, for an image set from script. |

The editor's **How it works** tab repeats this with an example. Its preview is the
real frame, so what it shows is what the tile will show. A widget can fetch
the internet (a weather tile, say) but not the box. The limit is 24 widgets,
each at most 12 files and 128 KiB together.

The editor also has a **Build with AI** tab, where a language model on the
box writes the widget from a description and puts its files in the editor for
you to read before saving. It runs on the box, so what you type stays there
and a build costs nothing; see [Build with AI](widget-builder.md).

## Admin token

The box makes a random 64-hex-character token on first boot and keeps it sealed
in its credential store, as `admin-token` (see
[Credentials](../reference/credentials.md)); `lososd` reads it from its own
credential directory. The token can change any setting, so whoever has it can
do what root can.

On a new, unclaimed box, the first LAN caller to submit `POST /api/setup/claim`
sets the owner password, becomes the first person who can sign in (an
administrator) and receives the token in the response. This route requires no
token, but stops accepting claims once the box has an owner. Set up the box
only on a trusted LAN, because the first caller becomes its owner. The box
returns the token only once, and the UI cannot fetch it again.

Nothing has to start before the first password, so `GET /api/setup/claim`
answers `ready: true` on an unclaimed box and the first-run wizard moves on
at once. A request that needs a service still on its first start (LosOS Repos,
say) answers `503` with `{"error": …, "ready": false, "waitingFor": …}` and
a `Retry-After`, and changes nothing.

The first-run wizard is that caller. After setup, people sign in at
`https://<box>/auth/` through LosOS Login, an open-source sign-in server
running on the box. lososd maintains the people file (storing passwords as
argon2id hashes), and LosOS Login reloads changes immediately. nginx checks
every `/api/` request with LosOS Login and forwards the person's name to
lososd, which grants access to the sections allowed by their groups.

The first person created is always an administrator. Anyone can change
their own password with `POST /api/set-password` (which also updates the
owner's LosOS Cloud password). Administrators manage other accounts on the
Users pane via `GET` and `POST /api/people` and
`POST /api/people/{access,password,remove}`; this pane appears only in
`standalone` mode (`GET /api/me`). lososd refuses to modify the owner, the
caller's own account or the last administrator. Because LosOS Login checks
the people file on every request, removals and group changes take effect on
the next click. Sessions are stored in rqlite, LosOS Login's own database,
which answers on the box alone, over TLS and with a password the box makes for
itself. Restarts and nightly reboots do not sign anyone out.

LosOS Cloud and LosOS Repos use the same sign-in flow. nginx checks LosOS Login
and sets `X-Losos-Cloud-User`, `X-Losos-Cloud-Name` and `X-Losos-Cloud-Email`
on every request to either app, stripping any values sent by a client. The
owner (`losos-owner`) has the account `notshared` in both apps, while everyone
else has an account with their sign-in name. LosOS Cloud
(`backend/src/cloud/auth.rs`) and LosOS Repos (`backend/src/forge/auth.rs`)
create an account on first visit, and lososd keeps names and email addresses in
sync with the people file. Requests to LosOS Repos that carry an
`Authorization` token (git or API calls) bypass LosOS Login.

Unauthenticated requests from either the LAN or the edge are redirected to
LosOS Login; neither app shows its own sign-in page. Over the edge, the
tunnel delivers requests from loopback with `X-Forwarded-Proto: https`
(trusted by nginx from loopback only), and lososd adds each public hostname
to LosOS Login's cookie domains. While LosOS Login is starting, both apps
return 503 with an auto-retrying page.

Both apps accept identity headers only on their Unix sockets
(`/run/losos-cloud/http.sock` and `/run/losos-repos/http.sock`, accessible
only to root and nginx); LosOS Repos's loopback port (`127.0.0.1:3000`)
accepts tokens and ignores headers. No local process can spoof a user to
either app. The names `notshared`, `shared` and `losos` are reserved for
the box's own accounts.

Anyone in the `losos-account` group (Own account on the Users pane) manages
their name and password via `GET` and `POST /api/account`. lososd makes their
email address, `<name>@` followed by `losos.mail.domain`, and writes it to the
people file again at every start.
LosOS Login stores authenticator apps and passkeys under
`/var/lib/losos-login-rqlite`, sealing each app's secret with a key from the
credential store. The Your account pane adds and removes them through LosOS
Login's API after re-entering the password, which stays valid for five
minutes.

An administrator can enforce two rules with `POST /api/people/rules`: mandatory
two-factor sign-in and password expiry after a set number of days. lososd marks
the people file with `losos-two-factor` (prompted on every sign-in) and
`losos-locked` for anyone a rule applies to. Locked accounts are denied LosOS
Cloud and LosOS Repos and can reach only their own account endpoints (`locked`
in `GET /api/me`). lososd refuses to enable mandatory two-factor sign-in until
the administrator has enrolled a second factor, and the spare key is never
locked. `POST /api/people/two-factor/reset` clears a person's second factors.

The token itself is still shown once, after the password is set, as the
**spare admin key**, with Copy and Print buttons. A request that carries it
skips LosOS Login and lososd checks the key itself, so the key opens the
admin pages while LosOS Login is not running. The sign-in dialog has a link
to enter it instead. A box set up before people had sign-in names
asks for the key once, together with a sign-in name and a password, to make
its first administrator.

A new password has to be at least 12 characters with a lower-case letter, an
upper-case letter, a digit and a symbol such as `-` or `!`. The wizard shows
the four rules with a tick each as you type.

An administrator adds rules of the box's own with `POST
/api/people/password-rules`, kept in `password-rules.json` beside the people
file and read by anyone signed in at `GET /api/password-rules`. They are a
script in [a language based on Rhai](../reference/password-rules.md), whose
interpreter (`backend/password-rules-core`) gives a script no file, network,
clock or program, and stops it after 50,000 steps. The admin pages run the same
code as WebAssembly to tick rules off. A script that stops working refuses every
new password until an administrator changes it. The body carries an example
password that has to keep every rule. lososd checks it and drops it, so rules
no password meets are refused. `POST /api/people`, `POST /api/people/password`
and `POST /api/set-password` check a new password against them. `losos-ctl
set-password`, which only root on the box can run, checks the four built-in
rules alone.

:::warning[Lost password and spare key]
There is no way to rotate the token from the box, since it has no shell.
Losing the password *and* the spare key means reinstalling from the install
medium, which wipes the disk.
:::

## Settings

Settings are Nix. The settings page generates `modules/overrides.nix` and
runs `nixos-rebuild switch`. So:

- A change takes a rebuild, not a restart.
- The box can be rebuilt from this repository plus that one file.
- `apply` replaces `overrides.nix` entirely. A setting the UI does not write
  is reset on the next save.
- The file is built as root, so it holds settings and nothing else: one
  attribute set of `losos.<name> = <value>;` lines, each on one line, where
  a value is `true`, `false`, `null`, a number, a string or a list of
  strings. Any other Nix in an apply (another NixOS option, `import`, a
  function call, `${`) is refused before anything is written.

### Advanced

**Settings, Advanced** lists every `losos.*` option the box declares, read
from the modules it runs. `nix/options-doc.nix` generates the document at
build time, and lososd serves it at `GET /api/options` with the current
`overrides.nix` joined in. Each row shows the option's description, its
default, the value the box is running with, and an editor for its type: a
switch, a number with its bounds, a choice, a text field, or one item per
line for a list.

- An option one of the other panes already edits (the name, the mesh
  settings, the hardening switches) is shown with its value and a link to that
  pane, so there is one place to change it.
- The three the installer writes (`targetDrives`, `tpm.enable`, `bios`) and
  the packages the build chooses are read-only. A line for one of them in
  `overrides.nix` would fail the next rebuild.
- Options marked **Careful** (`admin.*`, `cluster.*`, `hostName`,
  `storage.*`, `tls.*`, `upgradeFlakeUri`, …) ask once before the first
  change. A wrong value leaves a box with no shell to fix it from.
- **Use default** removes the line rather than writing the default's value, so
  when an update changes the default, the box uses the new one.
- A line in `overrides.nix` the box has no option for (a typo, a setting
  from another version) is shown in its own group and blocks Apply until it
  is removed. lososd refuses such a body too (`backend/state-core/src/options.rs`,
  `check_body`). It checks every line of an apply against the document:
  declared, not read-only, a value of the right kind, no `${`.

**Text** at the top right shows the same settings as the text of
`overrides.nix`, with [suggestions and marks under mistakes](../reference/code-editors.md)
while you write. **Use this text** takes its values into the settings, and Apply
sends them like any other change. An option you remove goes back to its
default. Comments are not kept.

The `losos` terminal client edits the same document without a browser:
`losos options` lists the options, `losos options get <name>` shows one with
its default and the values it takes, `losos options set <name> <value>`
changes it, and `losos options unset <name>` goes back to the default. It
refuses what the pane refuses, before it sends anything, and asks before a
**Careful** option unless given `--yes`. lososd checks the result again.

Everything written here goes through the same Apply and the same rebuild as
the other panes. `losos.edgeGateway.*` is left out because the appliance never reads
it.

### History and LosOS Repos

Every Apply, storage change and factory reset is one commit in `/etc/nixos`,
the repository the installer made. The commit is named after the
settings it changed, `Change hostName, cluster.enable`, with the before and
after of each in the body. **Settings, History** lists the last forty.

With `losos.configRepo.enable` (the default) and LosOS Repos on, lososd also
keeps the configuration in a private repository on LosOS Repos,
`<owner>/losos-config`, owned by the admin's own account (`notshared`).
lososd creates the account on the first sync, as LosOS Repos's administrator. A
reconciler in lososd runs every 30 s:

- it commits anything uncommitted and pushes the box's branch when LosOS
  Git is behind. The first push of a new box carries the whole tree and can
  take minutes; History says *Waiting* until it is done, and Apply works
  meanwhile;
- when LosOS Repos is ahead, because you cloned the repository, edited
  `modules/overrides.nix` and pushed, it checks the new `overrides.nix` the
  way Apply is checked, fast-forwards to it and starts a rebuild. A push
  that changes any other file (the flake, a module) is refused, because only
  `overrides.nix` is checked. A refused push is reported under History and
  the box stays on its own commit;
- when the two have diverged (a rewritten history) it does nothing and says so.
  Resolve it from a clone;
- while a rebuild is running, the push waits for the next tick.

**Sync now** on the History pane runs one tick immediately, in the web UI and
in the `losos` terminal client alike. Secrets never enter the repository.
`overrides.nix` carries option values only, and the token lososd authenticates
to LosOS Repos with is the admin token LosOS Repos writes on its first start,
`/var/lib/losos-repos/admin-token`, outside `/etc/nixos`. This uses no CI
runner. The box polls.

The clone address is shown on the pane (`http://<box>/git/<owner>/
losos-config.git`). The repository is private, so a computer needs a token of
its own (`losos repos setup`, [The terminal client](../manual/terminal)).
lososd connects to LosOS Repos on its loopback port with the admin token,
acting as the owner with `X-Losos-As` where a call is the owner's.

### Box-wide app settings

The Store pane has the settings that apply to everyone on LosOS Cloud and LosOS
Repos, the ones each app otherwise keeps on its own administration pages. Each
field is an option, `losos.cloud.trashDays` or one under `losos.repos.site.*`,
so it goes through Apply, its checks, History and the configuration repository
like any other setting. The Advanced pane shows their values and links to the
app's section on the Store pane (`/apps#cloud`, `/apps#git`) instead of drawing
a second editor (`ON_PANE` in `admin-ui/app/src/lib/option-value.ts`).

| Option | What it sets in the app |
| --- | --- |
| `losos.cloud.trashDays` | how many days a deleted file stays in the trash (1 to 365, default 30) |
| `losos.repos.site.requireSignIn` | `losos-repos serve --require-sign-in` |
| `losos.repos.site.defaultPrivate` | `--public-by-default` when `"public"` |
| `losos.repos.site.pushCreate` | `--push-create` |

`modules/cloud.nix` passes `trashDays` to the service as `--trash-days`, and
the service's hourly clean-up permanently deletes whatever has been in
someone's trash longer than that.

LosOS Repos's three are flags on its command line (`modules/repos.nix`), so
there is no page inside it to change them from.

:::note[What stays in the apps]
Everything an account sets for itself stays in the app. In LosOS Repos, the
owner's account is the administrator. LosOS Cloud has no administrator
inside it at all. LosOS Login decides who may use it, and everything
box-wide is a setting on the Store pane.
:::

## Backup, restore and erase

**Settings, Backup** sends the box's data to an S3-compatible bucket the
owner rents (Amazon S3, Glacier included, Backblaze B2, Wasabi, Cloudflare
R2, MinIO).
[restic](https://restic.net) does the copying and encrypts on the box before
anything leaves it, so the bucket holds ciphertext. The repository password
is the box's recovery code (`/var/secrets/losos-recovery-code`), which the
pane shows on request; without it nobody can open a backup.

A backup holds:

- `/var/lib/losos-cloud` and `/var/lib/losos-repos`, with the
  databases of LosOS Cloud and LosOS Repos copied first, each by its own
  engine, so a write during the copy cannot leave them inconsistent;
- the shared folder. When sharing is on it is an fscrypt policy, and Linux
  gives no ciphertext for a locked fscrypt file, so the script unlocks the
  policy for the copy and locks it again afterwards. restic's encryption
  covers it in the bucket;
- `modules/overrides.nix`, the home page's look, the proxy token and the
  people file LosOS Login reads.

On an `amazonaws.com` address the owner can pick a storage class: Glacier
Instant Retrieval, Glacier Flexible Retrieval or Glacier Deep Archive. restic
puts only the data packs in that class and keeps its own metadata in S3
Standard, so checking a code and tidying stay instant. A restore from Flexible
Retrieval or Deep Archive turns on restic's `s3-restore` feature, which asks
AWS to retrieve the packs from the archive and waits up to 48 hours; tidying
there never repacks (`--max-repack-size 0`), since a repack would need the same
retrieval. A lifecycle rule that moves the bucket to Glacier would move
restic's metadata there too, so you choose the class on the pane instead.

The pane also offers each storage order the box bought on the
[market](/in-depth/market.md) once its volume is ready. Backups then go
through the edge that sold it, to restic's REST protocol on
`/market/storage/<order>/`, with the same encryption as a bucket. The edge
opens the volume only to a key the box makes from its recovery code and the
order id (`POST /api/backup/target/bought`), so neither the edge nor the box
that holds the volume can read a backup, and a new box with the same code can
restore from it. The box keeps no secret for this target: the backup job makes
the key again from the code each time.

The bucket keeps the last seven. lososd runs each backup and restore as a
transient unit, `losos-backup-<job>`, started by systemd outside lososd's
`ProtectHome=true` sandbox. The bucket's keys are sealed in the credential
store and reach the unit through `LoadCredentialEncrypted=`, never on a
command line or in a plain file.

**Restore** takes the recovery code of the box that made the backup. The box
restores the newest snapshot. The apps stop, the box syncs the files back and
loads the databases (with `pg_restore --clean` on a box that still runs
PostgreSQL), the apps start, and the box checks the restored `overrides.nix`
like any apply and rebuilds. The code that opened the backup becomes this box's
recovery code. On an erased or reinstalled box, run the wizard, set up the same
bucket, then restore.

**Settings, Reset, Erase** deletes the data as well as the settings. lososd
runs it in phases kept in `state.json`, so it carries on with no tab open:

1. an optional backup. If it fails, the erase stops and nothing changes;
2. a countdown of `losos.reset.graceMinutes` (15 by default). Cancel stops
   it, and nothing on the box or outside it has changed yet;
3. leaving the edge: the box's custom domains are removed, a wallet bound to
   its names is unbound, its active market listings are closed, and it is
   taken off the registry (`POST /deregister`).
   Each step is tried even when the one before failed, and the report names
   the ones the edge did not confirm;
4. the default settings are committed and rebuilt, then lososd leaves a
   marker on `/persist` and reboots;
5. `losos-factory-wipe.service` runs early in the next boot, before
   `sysinit.target` and any data-owning service. It deletes everything
   under `/var` on `/persist` (app data and databases, rootless Docker and
   Swarm state, the people file, Windows share password hashes, onion keys,
   secrets, logs and caches), keeping only non-personal items: account
   UIDs, the erase report, the recovery-code disk key slot record and
   downloaded model weights.

   It then deletes fscrypt metadata, empties the data homes and credential
   store, and resets `/etc/nixos` to a single commit matching a fresh
   install. Finally, it overwrites free space once so deleted files cannot
   be recovered from free blocks (which can take several minutes on a large
   disk) and removes the marker last so an interrupted wipe resumes on the
   next boot.

:::danger[Only the first two steps can be cancelled]
Cancelling is possible in steps 1 and 2 only. `/nix`, `/etc/nixos` and the
disk's keyfile stay, so LosOS is still installed and the box opens the setup
wizard. `/var/lib/losos-erase/report.json` keeps what the erase removed outside
the box, as counts, and Settings, Reset shows it. `nix/tests/erase.nix` runs
the whole cycle against a RustFS bucket in one VM.
:::

## Users

Two data users, both without passwords or shells:

| User        | Owns                |
| ----------- | ------------------- |
| `notshared` | The owner's apps; their LosOS Cloud files carry this name |
| `shared`    | Mesh storage        |

Each has its own primary group and a mode-700 home, so neither can read the
other's files. `nix/tests/impermanence.nix` checks this.

## Upgrades and reboots

- **03:00.** lososd first moves `/etc/nixos` to the newest commit of
  `losos.configRepo.upstream.branch` (the release channel, below) at
  `losos.configRepo.upstream.url` (the GitHub repository), keeping the box's
  `modules/overrides.nix` and `modules/install-target.nix`. Then
  `system.autoUpgrade` rebuilds from `losos.upgradeFlakeUri`, which is
  `git+file:///etc/nixos#install`. Keep the `#install` fragment; without it
  the rebuild fails. When another file in `/etc/nixos` changed since the last
  update, the box keeps it and does not update; the History pane says so.
  **Update now** on the History pane, in the web UI or in the `losos`
  terminal client, runs this step at once, and then the rebuild when the step
  took a newer version.
- **00:07.** `midnight-reboot.timer` reboots unconditionally
  (`Persistent=true`, so a box that was off reboots once it is on). Because the
  root is rebuilt on boot, the reboot is how the box repairs itself.

### Release channels {#release-channels}

A box follows one of three branches, picked under Settings, History, Release
channel (`losos.updates.channel`):

| Channel   | Branch            | Moves                     |
| --------- | ----------------- | ------------------------- |
| Daily     | `channel/daily`   | Every night at 00:17 UTC  |
| Weekly    | `channel/weekly`  | Mondays at 00:17 UTC      |
| Monthly   | `channel/monthly` | The 1st at 00:17 UTC      |

Each move takes the newest commit of `main` whose CI run passed, the upload
to the binary cache included, so a box never builds a version that failed
its checks and never compiles what CI already built. Before LosOS 1.0.0 a
box follows the daily channel, and the weekly one from then on. "Every
change" (`main`) follows `main` itself, checked or not, and is for testing
LosOS.

A pull request labelled `hotfix` reaches every channel the same day. Once it is
merged, a bot cherry-picks it onto each channel that lacks it, CI and the cache
upload run on the result, and the channel moves when they pass. Boxes take it
at their next 03:00 update. A hotfix contains what is in this repository:
LosOS's own code, its Rust and npm dependencies and its module settings. A fix
inside NixOS itself, such as nginx or the kernel, arrives through the nixpkgs
pin like any other change.

Moving to a slower channel never installs an older version. Every commit on a
channel names the `main` commit it was made from (a `Channel-Base:` trailer),
and the box keeps the version it has until the channel has a newer one; the
History pane shows "Waiting for the channel" meanwhile.
`.github/workflows/channels.yml` and `.github/scripts/channels.py` move the
channels and apply the hotfixes, and no channel is ever force-pushed.
