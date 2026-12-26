---
title: Pomoc pri písaní kódu
sidebar_position: 4.8
slug: /reference/code-editors
---

# Pomoc pri písaní kódu

Editory na zariadení fungujú ako editor vo Visual Studio Code: pre
[pravidlá hesla](password-rules.md), [widgety](../manual/look-and-widgets.md#writing-a-widget),
[vaše aplikácie](../manual/apps.md#your-apps), [stránky](../manual/pages.md),
cloud-init pre [stroj](../in-depth/virtual-machines.md),
[nastavenia zariadenia ako text](../in-depth/administration.md#advanced), príkaz
[úlohy](../manual/jobs.md), [súbory YAML, JSON a skripty v LosOS Cloud](../manual/sharing-and-editing-together.md#open-a-file-to-edit-it)
a vzorce v [Sheets](../manual/sheets.md) a [Office](../manual/office.md).
Poznámky, stránky wiki a dokumenty majú časť tejto pomoci, uvedenú nižšie.

| Čo urobíte | Čo ukáže |
| --- | --- |
| Píšete slovo alebo bodku za hodnotou | Názvy a volania, ktoré tam patria, s tým, čo každé prijíma a znamená. Tab alebo Enter zapíše vybrané. |
| Stlačíte Ctrl+medzerník | Ten istý zoznam na ľubovoľnom mieste |
| Otvoríte zátvorku volania | Čo volanie prijíma, s farebne vyznačeným aktuálnym argumentom |
| Ukážete na slovo | Čo znamená |
| Urobíte chybu | Červenú čiaru pod ňou a dôvod, keď na ňu ukážete |

Po výbere volania prejde Tab na ďalšie miesto, ktoré treba vyplniť. Escape
zoznam zatvorí.

## Čo sa navrhuje \{#what-is-suggested}

| Kde | Čo |
| --- | --- |
| Pravidlá hesla | Slová jazyka, čo sa dá zistiť o hesle, a vaše vlastné názvy |
| Skript widgetu | Objekt `losos`, údaje a ich polia, súbory widgetu a vaše vlastné názvy |
| HTML a CSS widgetu | Značky a vlastnosti, farby zariadenia po `var(--` a súbory widgetu v `src`, `href` a `url()` |
| Aplikácia | Komponenty a ich vlastnosti, hodnoty, ktoré vlastnosť prijíma, hooky, čo dáva `useCollection`, údaje a vaše vlastné názvy |
| Stránka | Vlastné bloky stránky na začiatku riadka, komponenty po `<` a hodnoty ich vlastností |
| Štýly stránok | Vlastnosti a farby zariadenia |
| Workflow pre [Mesh CI](../manual/mesh-ci.md) | Kľúče na každej úrovni a ich hodnoty, akcie, ktoré Mesh CI má, a čo prijímajú, úlohy v `needs` a kontexty a funkcie v `${{ }}` s vašimi vlastnými úlohami, krokmi a výstupmi |
| Súbor Compose | Kľúče, ktoré číta [formát aplikácií](../in-depth/app-format.md), a služby, zväzky, siete, konfigurácie a tajomstvá zo súboru |
| cloud-init | Kľúče súboru `#cloud-config` a ich hodnoty |
| Nastavenia zariadenia | Každá možnosť podľa názvu, s predvolenou hodnotou, a hodnoty, ktoré prijíma |
| Súbor JSON | Názvy a hodnoty, ktoré používajú iné objekty v súbore |
| Príkaz shellu | Slová jazyka `sh`, bežné programy a premenné nastavené vyššie |
| Nastavenie služby z Obchodu | Nastavenia, ktoré číta jej obraz |
| Bunka so vzorcom v Sheets a riadok vzorcov nad ňou | Stĺpce hárka, celé stĺpce ako rozsahy tam, kde ich funkcia sčíta, a funkcie |
| Vzorec rovnice v Office | Príkazy TeXu s tým, čo prijímajú, grécke písmená, šípky a znaky a prostredia po `\begin{` |
| Hodnoty widgetu zostaveného z údajov | Čo obsahuje vybraný údaj po `m.`, položka po `it.` a čo vedia `stat.` a `fmt.`. V popise len medzi `{` a `}`. |
| [Poznámky](../manual/notes-and-knowledge-bases.md) | Po `[[` poznámky a súbory trezoru. Po `[[Poznámka#` nadpisy tej poznámky. Po `#` používané značky. |
| [Wiki](../manual/wiki.md) | Po `[[` stránky priestoru. Po `#` a písmene používané značky. |
| Dokument, prezentácia alebo súbor Markdown | V bloku kódu to, čo patrí do jeho jazyka: `js`, `jsx`, `html` alebo `css`. V súbore Markdown aj samotný jazyk. |

V súbore YAML sa označí aj kľúč, ktorý zariadenie odmietne alebo nečíta. Rovnako
nastavenie s hodnotou, ktorú by zariadenie odmietlo, a názov, ktorý má objekt JSON dvakrát.

Pri bežnom texte sa nenavrhuje nič. Ani pri ukážkach kódu na stránke, v poznámke
alebo vo wiki.

## Vo vlastnom editore \{#in-your-own-editor}

Terminálový klient má rovnakú pomoc pre iné editory. `losos lsp` je jazykový
server: editor ho spustí a hovorí s ním cez
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/).
Nepotrebuje zariadenie ani prihlásenie. Opisy sú v jazyku editora, ak je to
angličtina, slovenčina alebo nemčina, alebo v tom, ktorý určí `--lang`.

Riadi sa príponou súboru:

| Súbor | Číta sa ako |
| --- | --- |
| `.jsx` | Aplikácia, napríklad `app.jsx` v [repozitári aplikácie](../manual/apps.md#your-apps) |
| `.html`, `.css`, `.js` | Súbory widgetu. Navrhujú sa súbory, ktoré sú vedľa neho. |
| `overview.mdx`, `settings.storage.mdx` | Stránka s týmto názvom |
| `.tex` | Dokument TeXu, s pomocou vo vnútri jeho vzorcov |
| `.rhai` | Pravidlá hesla |
| `.yml`, `.yaml` | Workflow v priečinku `.github/workflows/` alebo s `on:` a `jobs:`, súbor Compose, ak sa volá `compose.yaml` alebo `docker-compose.yml` alebo má `services:`, a cloud-init, ak sa začína na `#cloud-config` |
| `user-data` | cloud-init |
| `.json`, `.canvas` | JSON |
| `.sh` | Skript pre `sh` |
| `overrides.nix` | Nastavenia zariadenia, kontrolované podľa toho, čo zariadenie prijme. V inom súbore `.nix` sa navrhujú len možnosti `losos.*`. |
| `.note` a `.md` v priečinku, v ktorom alebo nad ktorým je `.obsidian` | Poznámka. V odkazoch a značkách sa navrhujú ostatné poznámky a súbory toho priečinka. |
| `.md` v klone wiki, teda v priečinku s koncovkou `.wiki` | Stránka wiki |
| Každý iný `.md`, `.markdown`, `.paper`, `.slides` alebo `.tmplt` | Dokument s pomocou v blokoch kódu. Bloky `rhai` sa čítajú ako pravidlá hesla. |

[Nainštalujte klienta](../manual/terminal.md) a nastavte server v editore.
Nastavte ho pre priečinok, v ktorom píšete, a nie pre každý, lebo server číta
každý skript ako skript pre zariadenie.

Neovim, v súbore `init.lua`. Server sa spustí v priečinkoch so súborom
`.losos`, ktorý môže byť prázdny:

```lua
vim.filetype.add({ extension = { rhai = "rhai", mdx = "markdown" } })
vim.lsp.config("losos", {
  cmd = { "losos", "lsp" },
  filetypes = { "rhai", "javascriptreact", "markdown", "javascript", "html", "css", "yaml", "json", "sh", "nix" },
  root_markers = { ".losos" },
  workspace_required = true,
})
vim.lsp.enable("losos")
```

Helix, v súbore `.helix/languages.toml` v priečinku. Ak treba, pridajte záznam
ako pri `jsx` aj pre `html`, `css`, `javascript`, `markdown`,
`yaml`, `json`, `bash` alebo `nix`:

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

Visual Studio Code spúšťa jazykový server iba cez rozšírenie. Nainštalujte
[Generic LSP Client](https://github.com/llllvvuu/vscode-glspc) a pridajte toto do
`.vscode/settings.json` v priečinku:

```json
{
  "files.associations": { "*.rhai": "rust", "*.mdx": "markdown" },
  "glspc.serverCommand": "losos",
  "glspc.serverCommandArguments": ["lsp"],
  "glspc.languageId": "javascriptreact"
}
```

Rozšírenie obsluhuje v priečinku jeden jazyk. `glspc.languageId` je
`javascriptreact` pre aplikáciu, `html`, `css` alebo `javascript` pre widget,
`markdown` pre stránky, `yaml` pre súbory YAML, `json`, `shellscript` alebo `nix`
pre tieto súbory a `rust` pre pravidlá hesla,
ktorých syntax je podobná jazyku Rust.

Aplikácia aj workflow sú na zariadení, keď ich pošlete (push). Widget, stránku alebo
pravidlá hesla skopírujte do ich editora na zariadení: server tam nikdy nič
neuloží.
