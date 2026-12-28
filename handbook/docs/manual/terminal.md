---
title: The terminal client
sidebar_position: 10
slug: /manual/terminal
---

# The terminal client

![The Overview in the browser; the terminal client shows the same panes.](../img/overview.png)

`losos` is a terminal program that manages a box from another computer.
It shows the same panes as the admin pages, in the same words and colours,
and needs no SSH, because the box has none.

It signs in with LosOS Login, the box's own sign-in, the same way the admin
pages, LosOS Cloud and LosOS Repos do. You approve it in the browser. From
then on the terminal acts as you: your role, and the parts of the box you
were given. There is no separate terminal password, and no access token to
copy off the Access tokens pane.

It runs on 64-bit x86 Linux.

## Install the client

The [LosOS app](offline-and-installing#set-up-from-the-app) installs it for
you. To install it by hand:

```sh
tag=$(curl -fsSL 'https://api.github.com/repos/dasmatus/losos/releases?per_page=1' | sed -n 's/.*"tag_name": "\([^"]*\)".*/\1/p')
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag"
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag.sha256"
sha256sum -c "losos-linux-x86_64-$tag.sha256" && install -Dm755 "losos-linux-x86_64-$tag" ~/.local/bin/losos
```

This takes the newest [release](https://github.com/dasmatus/losos/releases)
of LosOS from GitHub, checks the program against its published checksum and
puts it in `~/.local/bin`. If the checksum does not match, nothing is
installed.

`losos` keeps the sign-in in the desktop's keychain (GNOME Keyring, KWallet
or KeePassXC) through `secret-tool`. On Debian and Ubuntu that is the
`libsecret-tools` package, on Fedora and Arch `libsecret`. It never writes
the tokens to a plain file.

## Sign in

```sh
losos login https://mattbox.local
losos
```

`login` takes the box's address from its screen. Use `https://`. LosOS Login
does not answer on plain `http://`; the box redirects that address to
`https://`.

A name ending in `.local` works on any computer, even one that cannot look
such names up itself. `losos` asks the network for the box by that name
first, the way the box announces itself, and asks the computer's own
lookup only when no box answers. If the name is still not found, `losos` says
so. The box's address from its screen, such as `https://192.168.1.20`, works
too.

The first time, if the box's certificate is its own, `losos` shows the
certificate's SHA-256 fingerprint. Compare it with the one your browser
shows for the box, and say yes if they match. From then on `losos` connects
only to a box with that certificate. If the box later shows a different
certificate, `losos` stops and says so. Run `login` again once you know why it
changed.

Then `losos` signs in with LosOS Login. It prints a link and a code:

```text
losos signs in to https://mattbox.local with LosOS Login. Open this link in a browser, sign in and approve the terminal:
  https://mattbox.local/auth/consent/openid/device-authorization?user_code=WDJBMJHT
The page shows the code WDJBMJHT. Waiting for the approval…
```

Open the link, sign in to LosOS Login as you always do, with your second
step if you have one, check that the page shows the same code, and choose
**Accept**. The terminal then continues by itself.

You never type your password into the terminal. LosOS Login gives it two
tokens: one that gives access to the box for an hour, and one that gets a new
pair when that runs out. If the terminal goes 30 days without being used, it
has to sign in again. Both stay in the keychain. A second `losos` on this
computer renews them together, so one cannot sign the other out by mistake.

The terminal acts as you. An administrator sees every pane it has. Anyone
else sees the parts they were given, the same ones the admin pages show
them, and a change they cannot make is refused. A person whom LosOS Login lets
open only their own account cannot use the terminal until they finish the
required step, in **Your account** on the admin pages.

```sh
losos logout https://mattbox.local
```

`logout` returns both tokens to LosOS Login and deletes its copies. The box
stops accepting them at once.

`losos` on its own opens the full-screen view: the sidebar on the left, the
pane on the right, the keys at the bottom. The header names who is signed
in. Arrows or `j` and `k` move, Enter changes a setting, Tab moves between
the sidebar and the pane, `/` searches the panes, `?` lists the rest and
`q` quits. A change stays a draft until you press `a` to apply it, and the
box asks before it rebuilds, as the admin pages do.

:::note[What stays in the admin pages]
Access tokens, the market, Diagrams and anything that wipes data stay in
the admin pages.
:::

## An old sign-in

A computer that signed in before, with an access token and a GPG key, still
has that sign-in in the keychain. `losos` does not use it. It says the
sign-in is the old access token, and that `losos login` signs in with LosOS
Login instead. `losos logout` removes the old sign-in. LosOS Login is the only
way to sign in.

## On the box's own network

The terminal's calls stay on the box's own network, the same as the admin
pages. LosOS Login, LosOS Cloud and LosOS Repos answer through the internet.
The terminal does not send its calls out that way, because those calls contain
the sign-in.

## Use LosOS Cloud and LosOS Repos from this computer

```sh
losos cloud setup
losos repos setup
```

Each sets up the computer you run it on with the sign-in `losos login`
made, so neither asks for your password. The **This computer** pane of the
full-screen view does the same with one key. Each person gets their own
LosOS Cloud app password and LosOS Repos token, in their own accounts.

`cloud setup` asks the box for an app password for this computer alone
and keeps it in the keychain where the file manager looks for it. LosOS
Cloud then appears in the file manager's sidebar (GNOME Files and other
file managers that read GTK bookmarks), and opening it shows your files
without asking for a password. The file manager asks once to accept the
box's own certificate when it first connects.

`git setup` asks the box for a LosOS Repos token for this computer alone
and keeps it in the keychain. git then gets it from `losos` whenever it
connects to the box, so cloning and pushing need no password:

```sh
git clone https://mattbox.local/repos/notshared/notes.git
```

When the box has its own certificate, the client tells git to accept exactly
that certificate's key, the same check `losos` makes.

Both are named after the computer, as in "LosOS on laptop". `--device`
picks another name. To take a computer's access away, delete its entry
under **Security** in LosOS Cloud's settings, or under **Applications** in
LosOS Repos's. Running a setup again replaces that computer's password or
token.

## Keep a folder in sync \{#keep-a-folder-in-sync}

```sh
losos sync
losos sync background on
```

The first makes `~/LosOS` and your files in LosOS Cloud the same once, both
ways. The second does it from now on, in the background, after every sign-in
to this computer. `losos sync status` shows the state of the sync and `losos
sync background off` stops it. `--folder` picks another folder, and `--watch`
keeps one `losos` running in the terminal instead.

What happens to a file changed on both sides is on
[the app's page](offline-and-installing#sync-with-the-app). A folder or a box
that was replaced needs `losos sync --fresh`, which compares every file again
and deletes none.

## In a script

`losos graph` asks the box a question in GraphQL and prints the answer as
JSON:

```sh
losos graph '{ boxState { mode } }'
```

It exits 1 when the box answers with an error, so a script can check it. If
the question has variables, put them after it as a JSON object. Write `-`
instead of the question to read it from stdin:

```sh
losos graph - < question.graphql
```

`losos call` sends one request to an edge and prints the answer.
`losos --help` lists every command.

`login` in a script prints the same link and waits. When the certificate is
the box's own, pass its SHA-256 as `--fingerprint`, the one your browser
shows, so the script does not have to ask.

`losos auth status` says who is signed in, and `losos auth token` prints the
access token for another program, renewed first if it is about to run out.
`losos auth login` and `losos auth logout` are the same as `losos login` and
`losos logout`. With `--json`, a command writes one JSON object per line,
such as `{"event":"approve","link":"…","code":"…"}` while it waits for you at
LosOS Login. Anyone with the token can act as you for up to an hour, so do
not write it down anywhere. [The box's API](../reference/api.md) shows how to
use it with `curl`.
