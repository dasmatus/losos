---
title: Help while you write code
sidebar_position: 4.8
slug: /reference/code-editors
---

# Help while you write code

The editors on the box work as the one in Visual Studio Code does, for
[password rules](password-rules.md), [widgets](../manual/look-and-widgets.md#writing-a-widget),
[your apps](../manual/apps.md#your-apps), [the pages](../manual/pages.md) and the
formulas of [Sheets](../manual/sheets.md) and [Office](../manual/office.md).
Notes, wiki pages and documents have a part of it, listed below.

| What you do | What it shows |
| --- | --- |
| Type a word, or a dot after a value | The names and calls that fit there, with what each one takes and means. Tab or Enter writes the chosen one. |
| Press Ctrl+Space | The same list at any place |
| Open the bracket of a call | What the call takes, with the current argument in colour |
| Point at a word | What it means |
| Make a mistake | A red line under it, with the reason when you point at it |

After you choose a call, Tab moves to the next place to fill in. Escape closes
the list.

## What is suggested

| Where | What |
| --- | --- |
| Password rules | The language's words, what a password can be asked, and your own names |
| A widget's script | The `losos` object, the readings and their fields, the widget's files and your own names |
| A widget's HTML and CSS | Tags and properties, the box's colours after `var(--`, and the widget's files in `src`, `href` and `url()` |
| An app | The components and their props, the values a prop takes, the hooks, what `useCollection` gives, the readings, and your own names |
| A page | The page's own blocks at the start of a line, the components after `<`, and the values their props take |
| The pages' stylesheet | Properties and the box's colours |
| A cell of formulas in Sheets, and the formula bar over it | The sheet's columns, whole columns as ranges where a function adds them up, and the functions |
| The formula of an equation in Office | TeX commands with what they take, Greek letters, arrows and signs, and the environments after `\begin{` |
| The figures of a widget built from readings | What the chosen reading holds after `m.`, the item after `it.`, and what `stat.` and `fmt.` can do. In the caption, only between `{` and `}`. |
| [Notes](../manual/notes-and-knowledge-bases.md) | After `[[`, the notes and files of the vault. After `[[Note#`, the headings of that note. After `#`, the tags in use. |
| [Wiki](../manual/wiki.md) | After `[[`, the pages of the space. After `#` and a letter, the tags in use. |
| A document, a presentation or a Markdown file | In a code block, what fits its language: `js`, `jsx`, `html` or `css`. In a Markdown file also the language itself. |

Ordinary text gets no suggestions. Neither do code samples on a page, in a note
or in a wiki.

## In your own editor

The terminal client has the same help for other editors. `losos lsp` is a
language server: an editor starts it and speaks the
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
with it. It needs no box and no sign-in. Descriptions come in the editor's
language when that is English, Slovak or German, or in the one `--lang` names.

It goes by the ending of a file's name:

| File | Read as |
| --- | --- |
| `.jsx` | An app, such as `app.jsx` in [an app's repository](../manual/apps.md#your-apps) |
| `.html`, `.css`, `.js` | A widget's files. The files beside it are the ones suggested. |
| `overview.mdx`, `settings.storage.mdx` | The page of that name |
| `.tex` | A TeX document, with help inside its formulas |
| `.rhai` | Password rules |
| `.note`, and `.md` below a folder with `.obsidian` in it | A note. The other notes and files of that folder are suggested in its links and tags. |
| `.md` in a clone of a wiki, a folder ending in `.wiki` | A wiki page |
| Any other `.md`, `.markdown`, `.paper`, `.slides` or `.tmplt` | A document, with help in its code blocks. `rhai` blocks are read as password rules. |

[Install the client](../manual/terminal.md) and tell the editor about the
server. Do it for the folder you write in and not for every folder, because the
server reads any script as one for the box.

Neovim, in `init.lua`. The server starts in folders with a file called
`.losos`, which can be empty:

```lua
vim.filetype.add({ extension = { rhai = "rhai", mdx = "markdown" } })
vim.lsp.config("losos", {
  cmd = { "losos", "lsp" },
  filetypes = { "rhai", "javascriptreact", "markdown", "javascript", "html", "css" },
  root_markers = { ".losos" },
  workspace_required = true,
})
vim.lsp.enable("losos")
```

Helix, in `.helix/languages.toml` in the folder. Add an entry like the one for
`jsx` for `html`, `css`, `javascript` or `markdown` when you need it:

```toml
[language-server.losos]
command = "losos"
args = ["lsp"]

[[language]]
name = "jsx"
language-servers = ["losos"]

[[language]]
name = "rhai"
scope = "source.rhai"
file-types = ["rhai"]
comment-token = "//"
indent = { tab-width = 4, unit = "    " }
language-servers = ["losos"]
```

Visual Studio Code starts a language server only through an extension. Install
[Generic LSP Client](https://github.com/llllvvuu/vscode-glspc) and add this to
`.vscode/settings.json` in the folder:

```json
{
  "files.associations": { "*.rhai": "rust", "*.mdx": "markdown" },
  "glspc.serverCommand": "losos",
  "glspc.serverCommandArguments": ["lsp"],
  "glspc.languageId": "javascriptreact"
}
```

The extension serves one language in a folder. `glspc.languageId` is
`javascriptreact` for an app, `html`, `css` or `javascript` for a widget,
`markdown` for pages and `rust` for password rules, whose syntax is close to
that of Rust.

An app is on the box once you push it. Copy a widget, a page or the password
rules into their editor on the box: the server never saves anything there.
