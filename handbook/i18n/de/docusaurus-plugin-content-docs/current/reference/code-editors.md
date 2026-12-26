---
title: Hilfe beim Schreiben von Code
sidebar_position: 4.8
slug: /reference/code-editors
---

# Hilfe beim Schreiben von Code

Die Editoren auf der Box arbeiten wie der in Visual Studio Code: für
[Passwortregeln](password-rules.md), [Widgets](../manual/look-and-widgets.md#writing-a-widget),
[deine Apps](../manual/apps.md#your-apps), [die Seiten](../manual/pages.md),
das cloud-init einer [Maschine](../in-depth/virtual-machines.md), die
[Einstellungen der Box als Text](../in-depth/administration.md#advanced), den
Befehl eines [Jobs](../manual/jobs.md),
[YAML-, JSON- und Shell-Dateien in LosOS Cloud](../manual/sharing-and-editing-together.md#open-a-file-to-edit-it)
und die Formeln von [Sheets](../manual/sheets.md) und [Office](../manual/office.md).
Notizen, Wiki-Seiten und Dokumente haben einen Teil davon, der unten steht.

| Was du tust | Was er zeigt |
| --- | --- |
| Ein Wort schreiben oder einen Punkt nach einem Wert | Die Namen und Aufrufe, die dort passen, mit dem, was jeder annimmt und bedeutet. Tab oder Enter schreibt den gewählten. |
| Strg+Leertaste drücken | Dieselbe Liste an jeder Stelle |
| Die Klammer eines Aufrufs öffnen | Was der Aufruf annimmt, mit dem aktuellen Argument in Farbe |
| Auf ein Wort zeigen | Was es bedeutet |
| Einen Fehler machen | Eine rote Linie darunter, mit dem Grund, wenn du darauf zeigst |

Nach der Wahl eines Aufrufs geht Tab zur nächsten Stelle, die auszufüllen ist.
Escape schließt die Liste.

## Was vorgeschlagen wird \{#what-is-suggested}

| Wo | Was |
| --- | --- |
| Passwortregeln | Die Wörter der Sprache, was sich über ein Passwort erfragen lässt, und deine eigenen Namen |
| Das Skript eines Widgets | Das Objekt `losos`, die Messwerte und ihre Felder, die Dateien des Widgets und deine eigenen Namen |
| HTML und CSS eines Widgets | Tags und Eigenschaften, die Farben der Box nach `var(--` und die Dateien des Widgets in `src`, `href` und `url()` |
| Eine App | Die Komponenten und ihre Props, die Werte, die ein Prop annimmt, die Hooks, was `useCollection` liefert, die Messwerte und deine eigenen Namen |
| Eine Seite | Die eigenen Blöcke der Seite am Anfang einer Zeile, die Komponenten nach `<` und die Werte ihrer Props |
| Das Stylesheet der Seiten | Eigenschaften und die Farben der Box |
| Ein Workflow für [Mesh CI](../manual/mesh-ci.md) | Die Schlüssel jeder Ebene und ihre Werte, die Actions, die Mesh CI hat, und was sie annehmen, die Jobs in `needs` sowie die Kontexte und Funktionen in `${{ }}` mit deinen eigenen Jobs, Schritten und Ausgaben |
| Eine Compose-Datei | Die Schlüssel, die das [App-Format](../in-depth/app-format.md) liest, und die Dienste, Volumes, Netzwerke, Configs und Secrets der Datei |
| cloud-init | Die Schlüssel einer `#cloud-config`-Datei und ihre Werte |
| Die Einstellungen der Box | Jede Option mit ihrem Namen und Standard, und die Werte, die sie annimmt |
| Eine JSON-Datei | Die Namen und Werte, die andere Objekte der Datei verwenden |
| Ein Shell-Befehl | Die Wörter von `sh`, gängige Programme und die weiter oben gesetzten Variablen |
| Eine Einstellung eines Dienstes aus dem Store | Die Einstellungen, die sein Image liest |
| Eine Zelle mit Formeln in Sheets und die Formelleiste darüber | Die Spalten des Blatts, ganze Spalten als Bereiche, wo eine Funktion sie addiert, und die Funktionen |
| Die Formel einer Gleichung in Office | TeX-Befehle mit dem, was sie annehmen, griechische Buchstaben, Pfeile und Zeichen und die Umgebungen nach `\begin{` |
| Die Werte eines Widgets aus Messwerten | Was der gewählte Messwert nach `m.` enthält, der Eintrag nach `it.` und was `stat.` und `fmt.` können. In der Beschriftung nur zwischen `{` und `}`. |
| [Notizen](../manual/notes-and-knowledge-bases.md) | Nach `[[` die Notizen und Dateien des Vaults. Nach `[[Notiz#` die Überschriften dieser Notiz. Nach `#` die benutzten Tags. |
| [Wiki](../manual/wiki.md) | Nach `[[` die Seiten des Bereichs. Nach `#` und einem Buchstaben die benutzten Tags. |
| Ein Dokument, eine Präsentation oder eine Markdown-Datei | In einem Codeblock, was zu seiner Sprache passt: `js`, `jsx`, `html` oder `css`. In einer Markdown-Datei auch die Sprache selbst. |

In YAML wird auch ein Schlüssel markiert, den die Box ablehnt oder nicht liest.
Ebenso eine Einstellung, deren Wert die Box ablehnen würde, und ein Name, den ein
JSON-Objekt zweimal hat.

Gewöhnlicher Text bekommt keine Vorschläge. Codebeispiele auf einer Seite, in
einer Notiz oder im Wiki auch nicht.

## Im eigenen Editor \{#in-your-own-editor}

Der Terminal-Client hat dieselbe Hilfe für andere Editoren. `losos lsp` ist ein
Sprachserver: Ein Editor startet ihn und spricht mit ihm über das
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/).
Er braucht keine Box und keine Anmeldung. Die Beschreibungen kommen in der
Sprache des Editors, wenn das Englisch, Slowakisch oder Deutsch ist, oder in
der, die `--lang` nennt.

Er richtet sich nach der Endung des Dateinamens:

| Datei | Gelesen als |
| --- | --- |
| `.jsx` | Eine App, etwa `app.jsx` im [Repository einer App](../manual/apps.md#your-apps) |
| `.html`, `.css`, `.js` | Die Dateien eines Widgets. Vorgeschlagen werden die Dateien daneben. |
| `overview.mdx`, `settings.storage.mdx` | Die Seite mit diesem Namen |
| `.tex` | Ein TeX-Dokument, mit Hilfe in seinen Formeln |
| `.rhai` | Passwortregeln |
| `.yml`, `.yaml` | Ein Workflow in `.github/workflows/` oder mit `on:` und `jobs:`, eine Compose-Datei, wenn sie `compose.yaml` oder `docker-compose.yml` heißt oder `services:` hat, und cloud-init, wenn sie mit `#cloud-config` beginnt |
| `user-data` | cloud-init |
| `.json`, `.canvas` | JSON |
| `.sh` | Ein Skript für `sh` |
| `overrides.nix` | Die Einstellungen der Box, geprüft daran, was die Box annimmt. In jeder anderen `.nix`-Datei werden nur die Optionen `losos.*` vorgeschlagen. |
| `.note` und `.md` unterhalb eines Ordners, in dem `.obsidian` liegt | Eine Notiz. In Links und Tags werden die anderen Notizen und Dateien dieses Ordners vorgeschlagen. |
| `.md` im Klon eines Wikis, einem Ordner mit der Endung `.wiki` | Eine Wiki-Seite |
| Jede andere `.md`, `.markdown`, `.paper`, `.slides` oder `.tmplt` | Ein Dokument mit Hilfe in den Codeblöcken. `rhai`-Blöcke werden als Passwortregeln gelesen. |

[Installiere den Client](../manual/terminal.md) und trage den Server im Editor
ein. Tu das für den Ordner, in dem du schreibst, und nicht für jeden, denn der
Server liest jedes Skript als eines für die Box.

Neovim, in `init.lua`. Der Server startet in Ordnern mit einer Datei namens
`.losos`, die leer sein kann:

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

Helix, in `.helix/languages.toml` im Ordner. Füge bei Bedarf einen Eintrag wie
den für `jsx` auch für `html`, `css`, `javascript`, `markdown`,
`yaml`, `json`, `bash` oder `nix` hinzu:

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

Visual Studio Code startet einen Sprachserver nur über eine Erweiterung.
Installiere [Generic LSP Client](https://github.com/llllvvuu/vscode-glspc) und
füge dies in `.vscode/settings.json` im Ordner ein:

```json
{
  "files.associations": { "*.rhai": "rust", "*.mdx": "markdown" },
  "glspc.serverCommand": "losos",
  "glspc.serverCommandArguments": ["lsp"],
  "glspc.languageId": "javascriptreact"
}
```

Die Erweiterung bedient eine Sprache pro Ordner. `glspc.languageId` ist
`javascriptreact` für eine App, `html`, `css` oder `javascript` für ein Widget,
`markdown` für Seiten, `yaml` für YAML-Dateien, `json`, `shellscript` oder `nix`
für diese Dateien und `rust` für Passwortregeln,
deren Syntax der von Rust ähnlich ist.

Eine App oder ein Workflow ist auf der Box, sobald du sie pushst. Kopiere ein Widget, eine Seite
oder die Passwortregeln in ihren Editor auf der Box: Der Server speichert dort
nie etwas.
