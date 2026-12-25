---
title: The language of password rules
sidebar_position: 4.7
slug: /reference/password-rules
---

# The language of password rules

An administrator writes the box's own password rules under **Settings > Users >
Password rules** ([Password rules](../manual/sign-in-and-spare-key.md#password-rules)).
The rules are a script in a small language based on
[Rhai](https://rhai.rs/book/).

## A rule

A rule is `rule`, a sentence in quotes and a check in braces. People read the
sentence when they choose a password. The last line of the check has to be
`true` when the password keeps the rule and `false` when it does not.

```rust
let ours = ["losos", "salmon"];

rule "At least 16 characters" {
    password.len() >= 16
}

rule "No word of ours" {
    !password.has(ours)
}

rule "The digits add up to 25" {
    let sum = 0;
    for digit in password.find_all("[0-9]") {
        sum += digit.parse_int();
    }
    sum == 25
}
```

What stands outside the rules, such as `ours` above, runs first, and every rule
can read it. `//` starts a comment.

## What a check can read

| Name | What it is |
| --- | --- |
| `password` | The password being checked |
| `name` | The sign-in name of the person it is for |
| `year` | The current year in UTC, such as `2026` |
| `now` | The seconds since 1 January 1970 |

## What a check can ask

| Call | Answer |
| --- | --- |
| `password.len()` | How many characters it has |
| `password.lowercase()` | How many small letters |
| `password.uppercase()` | How many capital letters |
| `password.digits()` | How many digits |
| `password.symbols()` | How many characters that are neither a letter, a digit nor a space |
| `password.has("river")` | Whether it contains the word. Capitals and small letters count as the same. |
| `password.has(["river", "lake"])` | Whether it contains any of the words |
| `password.times("a")` | How often it contains the word, or the words of a list |
| `password.matches("^[A-Z]")` | Whether a [regular expression](https://docs.rs/regex/latest/regex/#syntax) matches |
| `password.find_all("[0-9]+")` | A list of every match |

The rest is Rhai: `let`, `if`, `for`, `while`, `loop`, whole numbers, text,
lists, maps and their functions, such as `sub_string`, `split`, `parse_int` and
`contains`. Rhai's own `contains` tells capitals from small letters.

These parts of Rhai are switched off: functions and closures of your own,
modules, `eval`, `return`, `throw`, `try`, numbers with a decimal point and the
clock. A script reads no file and no network, and runs no program.

## Help while you type

The editor on the page works as the one in Visual Studio Code does:

| What you do | What it shows |
| --- | --- |
| Type a word, or a dot after a value | The names and calls that fit there, with what each one takes and means. Tab or Enter writes the chosen one. |
| Press Ctrl+Space | The same list at any place |
| Open the bracket of a call | What the call takes, with the current argument in colour |
| Point at a word | What it means |
| Make a mistake | A red line under it |

After you choose a call, Tab moves to the next place to fill in. Escape closes
the list.

## In your own editor

The terminal client has the same help for other editors. `losos lsp` is a
language server: an editor starts it and speaks the
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
with it. It gives suggestions, descriptions, what a call takes, mistakes and
the list of rules. It needs no box and no sign-in. Descriptions come in the
editor's language when that is English, Slovak or German, or in the one
`--lang` names.

[Install the client](../manual/terminal.md), keep the rules in a file that ends
in `.rhai`, and tell the editor about the server.

Neovim, in `init.lua`:

```lua
vim.filetype.add({ extension = { rhai = "rhai" } })
vim.lsp.config("losos", { cmd = { "losos", "lsp" }, filetypes = { "rhai" } })
vim.lsp.enable("losos")
```

Helix, in `languages.toml`:

```toml
[language-server.losos]
command = "losos"
args = ["lsp"]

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
`.vscode/settings.json` in the folder with the rules. It shows the rules in the
colours of Rust, whose syntax is close:

```json
{
  "files.associations": { "*.rhai": "rust" },
  "glspc.serverCommand": "losos",
  "glspc.serverCommandArguments": ["lsp"],
  "glspc.languageId": "rust"
}
```

When the rules are done, copy them into the page. The server never saves them to
a box.

## Limits

| What | At most |
| --- | --- |
| Rules | 30 |
| A rule's sentence | 160 characters, on one line |
| The script | 64 KiB |
| Steps for one password | 50,000 |
| A text the script makes | 4,096 bytes |
| Entries in a list or a map | 500 |
| Different regular expressions | 40, of 1,000 characters each |

A script that goes over a limit is stopped and refused.

## When a script is wrong

The page checks the script while you type and names the first mistake with its
line. The box checks it again when you save, once for your example password and
once for the name of every person, and refuses a script that fails for one of
them.

A rule can also fail later, for a password nobody tried. The box then refuses
that password and says which rule stopped. The four rules every password keeps
are apart from the script and always apply.

## Examples

**Examples** on the page holds these rules, each with its code.

Harder to guess: at least 16 characters, not the person's sign-in name, no
common words, not this year.

From [The Password Game](https://neal.fun/password-game/) by Neal Agarwal:

| Rule | What counts |
| --- | --- |
| The digits add up to 25 | Every digit from 0 to 9, one by one |
| A month of the year | In English, Slovak or German |
| A Roman numeral | The capitals I, V, X, L, C, D and M |
| Roman numerals multiply to 35 | Each unbroken run of those capitals is one number, so `V-VII` is 35 |
| A sponsor | Pepsi, Starbucks or Shell |
| A two-letter element | Written as in the periodic table, such as `He` |
| Atomic numbers add up to 200 | Every element, left to right. Two letters come first, so `Co` is cobalt. |
| Today's moon | The emoji of the moon's phase today, a day either way |
| A leap year | Four digits in a row, from 1000 on |
| 🥚, 🏋️ and three 🐛 | The emoji itself |
| An affirmation | I am loved, I am worthy or I am enough |
| Its own length | The number of characters, written in digits |
| A prime length | The number of characters is a prime |
