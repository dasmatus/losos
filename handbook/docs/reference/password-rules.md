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

The editor suggests what fits, says what a word means and marks a mistake.
[Help while you write code](code-editors.md) lists what it does, and how to
have the same in Neovim, Helix or Visual Studio Code: keep the rules in a file
that ends in `.rhai`.

## Limits

| What | At most |
| --- | --- |
| Rules | 30 |
| A rule's sentence | 160 characters, on one line |
| The script | 64 KiB |
| Steps for one password | 250,000 |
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
