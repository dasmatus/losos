---
title: Jazyk pravidiel hesla
sidebar_position: 4.7
slug: /reference/password-rules
---

# Jazyk pravidiel hesla

Správca píše vlastné pravidlá hesla zariadenia v časti **Nastavenia >
Používatelia > Pravidlá hesla**
([Pravidlá hesla](../manual/sign-in-and-spare-key.md#password-rules)).
Pravidlá sú skript v malom jazyku založenom na [Rhai](https://rhai.rs/book/).

## Pravidlo \{#a-rule}

Pravidlo tvorí slovo `rule`, veta v úvodzovkách a kontrola v zložených
zátvorkách. Vetu ľudia čítajú, keď si volia heslo. Posledný riadok kontroly musí
byť `true`, keď heslo pravidlo spĺňa, a `false`, keď nie.

```rust
let ours = ["losos", "salmon"];

rule "Aspoň 16 znakov" {
    password.len() >= 16
}

rule "Žiadne z našich slov" {
    !password.has(ours)
}

rule "Súčet číslic je 25" {
    let sum = 0;
    for digit in password.find_all("[0-9]") {
        sum += digit.parse_int();
    }
    sum == 25
}
```

Čo stojí mimo pravidiel, napríklad `ours` vyššie, sa vykoná ako prvé a môže to
čítať každé pravidlo. `//` začína komentár.

## Čo môže kontrola čítať \{#what-a-check-can-read}

| Názov | Čo to je |
| --- | --- |
| `password` | Overované heslo |
| `name` | Prihlasovacie meno človeka, ktorému patrí |
| `year` | Aktuálny rok v UTC, napríklad `2026` |
| `now` | Počet sekúnd od 1. januára 1970 |

## Na čo sa môže kontrola pýtať \{#what-a-check-can-ask}

| Volanie | Odpoveď |
| --- | --- |
| `password.len()` | Koľko má znakov |
| `password.lowercase()` | Koľko má malých písmen |
| `password.uppercase()` | Koľko má veľkých písmen |
| `password.digits()` | Koľko má číslic |
| `password.symbols()` | Koľko má znakov, ktoré nie sú písmeno, číslica ani medzera |
| `password.has("river")` | Či obsahuje slovo. Veľké a malé písmená sa nerozlišujú. |
| `password.has(["river", "lake"])` | Či obsahuje niektoré zo slov |
| `password.times("a")` | Koľkokrát obsahuje slovo alebo slová zoznamu |
| `password.matches("^[A-Z]")` | Či vyhovuje [regulárnemu výrazu](https://docs.rs/regex/latest/regex/#syntax) |
| `password.find_all("[0-9]+")` | Zoznam všetkých zhôd |

Zvyšok je Rhai: `let`, `if`, `for`, `while`, `loop`, celé čísla, text, zoznamy,
mapy a ich funkcie, napríklad `sub_string`, `split`, `parse_int` a `contains`.
Funkcia `contains` z Rhai rozlišuje veľké a malé písmená.

Tieto časti Rhai sú vypnuté: vlastné funkcie a uzávery, moduly, `eval`,
`return`, `throw`, `try`, desatinné čísla a hodiny. Skript nečíta súbory ani
sieť a nespúšťa programy.

## Pomoc pri písaní \{#help-while-you-type}

Editor na stránke funguje ako editor vo Visual Studio Code:

| Čo urobíte | Čo ukáže |
| --- | --- |
| Píšete slovo alebo bodku za hodnotou | Názvy a volania, ktoré tam patria, s tým, čo každé prijíma a znamená. Tab alebo Enter zapíše vybrané. |
| Stlačíte Ctrl+medzerník | Ten istý zoznam na ľubovoľnom mieste |
| Otvoríte zátvorku volania | Čo volanie prijíma, s farebne vyznačeným aktuálnym argumentom |
| Ukážete na slovo | Čo znamená |
| Urobíte chybu | Červenú čiaru pod ňou |

Po výbere volania prejde Tab na ďalšie miesto, ktoré treba vyplniť. Escape
zoznam zatvorí.

## Vo vlastnom editore \{#in-your-own-editor}

Terminálový klient má rovnakú pomoc pre iné editory. `losos lsp` je jazykový
server: editor ho spustí a hovorí s ním cez
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/).
Dáva návrhy, opisy, čo volanie prijíma, chyby a zoznam pravidiel. Nepotrebuje
zariadenie ani prihlásenie. Opisy sú v jazyku editora, ak je to angličtina,
slovenčina alebo nemčina, alebo v tom, ktorý určí `--lang`.

[Nainštalujte klienta](../manual/terminal.md), uložte pravidlá do súboru s
príponou `.rhai` a nastavte server v editore.

Neovim, v súbore `init.lua`:

```lua
vim.filetype.add({ extension = { rhai = "rhai" } })
vim.lsp.config("losos", { cmd = { "losos", "lsp" }, filetypes = { "rhai" } })
vim.lsp.enable("losos")
```

Helix, v súbore `languages.toml`:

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

Visual Studio Code spúšťa jazykový server iba cez rozšírenie. Nainštalujte
[Generic LSP Client](https://github.com/llllvvuu/vscode-glspc) a pridajte toto do
`.vscode/settings.json` v priečinku s pravidlami. Pravidlá zobrazí vo farbách
jazyka Rust, ktorý má podobnú syntax:

```json
{
  "files.associations": { "*.rhai": "rust" },
  "glspc.serverCommand": "losos",
  "glspc.serverCommandArguments": ["lsp"],
  "glspc.languageId": "rust"
}
```

Hotové pravidlá skopírujte do stránky. Server ich nikdy neuloží do zariadenia.

## Limity \{#limits}

| Čo | Najviac |
| --- | --- |
| Pravidlá | 30 |
| Veta pravidla | 160 znakov na jednom riadku |
| Skript | 64 KiB |
| Kroky pre jedno heslo | 50 000 |
| Text, ktorý skript vytvorí | 4 096 bajtov |
| Položky zoznamu alebo mapy | 500 |
| Rôzne regulárne výrazy | 40, každý do 1 000 znakov |

Skript, ktorý prekročí limit, sa zastaví a zariadenie ho odmietne.

## Keď je v skripte chyba \{#when-a-script-is-wrong}

Stránka skript overuje, kým píšete, a prvú chybu pomenuje aj s riadkom. Pri
ukladaní ho zariadenie overí znova, raz pre vaše vzorové heslo a raz pre meno
každého človeka, a odmietne skript, ktorý pri niektorom zlyhá.

Pravidlo môže zlyhať aj neskôr, pri hesle, ktoré nikto neskúsil. Zariadenie
vtedy heslo odmietne a povie, ktoré pravidlo sa zastavilo. Štyri pravidlá, ktoré
spĺňa každé heslo, so skriptom nesúvisia a platia vždy.

## Príklady \{#examples}

**Príklady** na stránke obsahujú tieto pravidlá, každé aj s kódom.

Ťažšie uhádnuteľné: aspoň 16 znakov, bez prihlasovacieho mena človeka, bez
bežných slov, bez tohto roka.

Z hry [The Password Game](https://neal.fun/password-game/) od Neala Agarwala:

| Pravidlo | Čo sa počíta |
| --- | --- |
| Súčet číslic je 25 | Každá číslica od 0 do 9, jedna po druhej |
| Názov mesiaca | Po anglicky, slovensky alebo nemecky |
| Rímska číslica | Veľké písmená I, V, X, L, C, D a M |
| Súčin rímskych číslic je 35 | Každý neprerušený sled týchto písmen je jedno číslo, takže `V-VII` je 35 |
| Sponzor | Pepsi, Starbucks alebo Shell |
| Dvojpísmenový prvok | Napísaný ako v periodickej tabuľke, napríklad `He` |
| Súčet protónových čísel je 200 | Každý prvok zľava doprava. Prednosť majú dve písmená, takže `Co` je kobalt. |
| Dnešný mesiac | Emoji dnešnej fázy mesiaca, plus alebo mínus deň |
| Priestupný rok | Štyri číslice za sebou, od 1000 |
| 🥚, 🏋️ a tri 🐛 | Samotné emoji |
| Povzbudenie | I am loved, I am worthy alebo I am enough |
| Vlastná dĺžka | Počet znakov napísaný číslicami |
| Prvočíselná dĺžka | Počet znakov je prvočíslo |
