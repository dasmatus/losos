---
title: AI tools on your computer
sidebar_position: 10.5
slug: /manual/ai-agents
---

# AI tools on your computer

![The LosOS companion approved in a tool.](../img/ai-companion.png)

The terminal client can find the AI tools on your computer and put the
**LosOS companion** in them. The companion lets a tool look through your
files in LosOS Cloud and your repositories in LosOS Repos, so you can ask it
about your own notes and code, and do more on the box when you let it. By
default it only reads.

This runs on your computer, in the terminal client, because the admin pages
have no access to your computer. The companion signs in with LosOS Login, the
box's own sign-in, in your browser.

## Which tools

| Tool | How the companion goes in |
|---|---|
| Claude Code | as a plugin, through `claude plugin` |
| GitHub Copilot CLI | as a plugin, through `copilot plugin` |
| Codex | as a plugin, through `codex plugin` |
| Gemini CLI | as an extension, through `gemini extensions` |
| Qwen Code | as an extension, through `qwen extensions` |
| opencode | an entry in `~/.config/opencode/opencode.json` |
| Claude Desktop | an entry in `~/.config/Claude/claude_desktop_config.json` |
| Cursor | an entry in `~/.cursor/mcp.json` |
| VS Code and VSCodium | an entry in `mcp.json` in the editor's user settings |
| Cline | an entry in its MCP settings inside VS Code |
| T3 Code | an entry in `~/.config/t3/t3.json` |
| Windsurf | an entry in `~/.codeium/windsurf/mcp_config.json` |
| Zed | an entry under `context_servers` in Zed's `settings.json` |
| LM Studio | an entry in `~/.lmstudio/mcp.json` |
| derisk Agent, on LosOS Desktop | an entry in `~/.config/derisk-agent/mcp.json` |

A tool is found by its program on your `PATH` or by its settings folder.
`losos agents` lists what it found:

```sh
losos agents
```

## Put the companion in

```sh
losos agents install --host https://mattbox.local
```

Use your box's address. If the terminal client is already connected to the
box (see [The terminal client](terminal)), you can leave `--host` out.

It asks about each tool it found, one at a time. It changes nothing in a
tool you say no to. Name the tools to do only those, and add `--yes` to
skip the questions:

```sh
losos agents install claude-code zed --yes
```

If this computer has never connected to the box, the client shows the
fingerprint of the box's certificate. Compare it with the one your browser
shows for the box, and say yes if they match. From then on the companion
connects only to a box with that certificate.

Then the companion signs in. The client prints a link and a code:

```text
The companion signs in to https://mattbox.local with LosOS Login. Open this link in a browser, sign in and approve the LosOS companion:
  https://mattbox.local/auth/consent/openid/device-authorization?user_code=WDJBMJHT
The page shows the code WDJBMJHT. Waiting for the approval…
```

Open the link, sign in to LosOS Login as you always do, with your second
step if you have one, check that the page shows the same code, and choose
**Accept**. The terminal continues by itself.

Before it changes a settings file, the client copies it to
`~/.local/share/losos/companion/backups/`. It changes only its own entry
and leaves your comments and your other servers as they were. Restart a
tool that was open so it loads the companion.

Gemini CLI asks whether you trust the folder it installs from. Your yes to
Gemini CLI answers that too. The client adds only the companion's own
folder to Gemini's list of trusted folders, and takes it off the list again
when you remove the companion. Gemini CLI starts MCP servers, the companion
among them, only in folders you trust.

## What the companion can do

Once it is in, the tool gets one tool from the companion for each thing the
box does: LosOS Cloud files, photos, calendars and contacts, LosOS Repos,
LosOS Mail, LosOS Chat, Office, the apps, the box's settings and the rest.
Each says what it does and what it needs, so you can just ask.

On a box whose edge hosts T3 Code, any signed-in member with relevant access
can also use the T3 Code virtual environment tools (`t3code_exec`,
`t3code_file_read`, `t3code_file_write`, `t3code_files`) to run commands and
read, write or list files in the autobalanced virtual machine. They follow the
read/write companion setting. The route `GET /api/t3code/edge` stays
admin-only and is never exposed to AI tools.

Reads always work. A tool that changes something works only once you let
your AI tools change things; until then the box answers it with "your AI
tools only read". A tool that cannot be undone, such as deleting a file or
sending a mail, also needs your yes each time: the AI tool has to ask you
and name the tool when it calls it. Messages in super duper secure
messaging mode (SDSMM) are not available to AI tools unless you allow that too.

Some things are never a tool: making access tokens or app passwords,
passwords and sign-in, the recovery code, and what your AI tools may do.

LosOS Mail is there only on a box that shares its storage in a mesh. Notes
are files in LosOS Cloud, so the companion finds and searches them with the
Cloud tools.

The companion acts as you. A person with their own account on the box gets
their own files, not yours, and an administrator's pages only when that
person allows it.

## How it stays safe

The companion never receives your password. You type it into LosOS Login in your
browser, and LosOS Login gives the companion two tokens: one that gives access
to the box for an hour, and one that gets a new pair when the first expires. If
the companion goes 30 days without being used, it has to sign in again.

The box checks every call those tokens make against what you allowed, so
the companion reaches nothing you did not let it reach. A person whose
account is waiting for a second step or a new password cannot sign the
companion in until that is done.

The tokens are kept in your desktop's keychain, the same place the terminal
client keeps everything else. The client never writes them into an AI tool's
settings. Each tool starts the companion, and the companion reads the
keychain.

## Take it out again

```sh
losos agents remove
```

It asks about each tool the companion is in and takes it out, and puts each
settings file back as it was. Once the companion is in no tool, the client
signs it out. It revokes both tokens at LosOS Login and deletes them from the
keychain. The box stops accepting them within a minute.
