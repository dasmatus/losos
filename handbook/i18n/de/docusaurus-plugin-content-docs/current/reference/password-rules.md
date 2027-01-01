---
title: Die Sprache der Passwortregeln
sidebar_position: 4.7
slug: /reference/password-rules
---

# Die Sprache der Passwortregeln

Ein Administrator schreibt die eigenen Passwortregeln der Box unter
**Einstellungen > Benutzer > Passwortregeln**
([Passwortregeln](../manual/sign-in-and-spare-key.md#password-rules)). Die
Regeln sind ein Skript in einer kleinen Sprache auf Basis von
[Rhai](https://rhai.rs/book/).

## Eine Regel \{#a-rule}

Eine Regel besteht aus `rule`, einem Satz in Anführungszeichen und einer Prüfung
in geschweiften Klammern. Den Satz lesen die Leute, wenn sie ein Passwort
wählen. Die letzte Zeile der Prüfung muss `true` sein, wenn das Passwort die
Regel erfüllt, und `false`, wenn nicht.

```rust
let ours = ["losos", "salmon"];

rule "Mindestens 16 Zeichen" {
    password.len() >= 16
}

rule "Keines unserer Wörter" {
    !password.has(ours)
}

rule "Die Ziffern ergeben zusammen 25" {
    let sum = 0;
    for digit in password.find_all("[0-9]") {
        sum += digit.parse_int();
    }
    sum == 25
}
```

Was außerhalb der Regeln steht, wie `ours` oben, läuft zuerst, und jede Regel
kann es lesen. `//` beginnt einen Kommentar.

## Was eine Prüfung lesen kann \{#what-a-check-can-read}

| Name | Was es ist |
| --- | --- |
| `password` | Das geprüfte Passwort |
| `name` | Der Anmeldename der Person, der es gehört |
| `year` | Das aktuelle Jahr in UTC, etwa `2026` |
| `now` | Die Sekunden seit dem 1. Januar 1970 |

## Was eine Prüfung fragen kann \{#what-a-check-can-ask}

| Aufruf | Antwort |
| --- | --- |
| `password.len()` | Wie viele Zeichen es hat |
| `password.lowercase()` | Wie viele Kleinbuchstaben |
| `password.uppercase()` | Wie viele Großbuchstaben |
| `password.digits()` | Wie viele Ziffern |
| `password.symbols()` | Wie viele Zeichen, die weder Buchstabe noch Ziffer noch Leerzeichen sind |
| `password.has("river")` | Ob es das Wort enthält. Groß- und Kleinbuchstaben gelten als gleich. |
| `password.has(["river", "lake"])` | Ob es eines der Wörter enthält |
| `password.times("a")` | Wie oft es das Wort oder die Wörter einer Liste enthält |
| `password.matches("^[A-Z]")` | Ob ein [regulärer Ausdruck](https://docs.rs/regex/latest/regex/#syntax) passt |
| `password.find_all("[0-9]+")` | Eine Liste aller Treffer |

Der Rest ist Rhai: `let`, `if`, `for`, `while`, `loop`, ganze Zahlen, Text,
Listen, Maps und ihre Funktionen, etwa `sub_string`, `split`, `parse_int` und
`contains`. Rhais eigenes `contains` unterscheidet Groß- und Kleinbuchstaben.

Diese Teile von Rhai sind ausgeschaltet: eigene Funktionen und Closures, Module,
`eval`, `return`, `throw`, `try`, Kommazahlen und die Uhr. Ein Skript liest
keine Datei und kein Netzwerk und startet kein Programm.

## Hilfe beim Schreiben \{#help-while-you-type}

Der Editor schlägt vor, was passt, sagt, was ein Wort bedeutet, und markiert
einen Fehler. [Hilfe beim Schreiben von Code](code-editors.md) zählt auf, was er
tut und wie Sie dasselbe in Neovim, Helix oder Visual Studio Code bekommen:
Speichern Sie die Regeln in einer Datei mit der Endung `.rhai`.

## Grenzen \{#limits}

| Was | Höchstens |
| --- | --- |
| Regeln | 30 |
| Der Satz einer Regel | 160 Zeichen in einer Zeile |
| Das Skript | 64 KiB |
| Schritte für ein Passwort | 250.000 |
| Ein Text, den das Skript erzeugt | 4.096 Byte |
| Einträge in einer Liste oder Map | 500 |
| Verschiedene reguläre Ausdrücke | 40 mit je bis zu 1.000 Zeichen |

Ein Skript, das eine Grenze überschreitet, wird angehalten und abgelehnt.

## Wenn ein Skript falsch ist \{#when-a-script-is-wrong}

Die Seite prüft das Skript, während du tippst, und nennt den ersten Fehler mit
seiner Zeile. Beim Speichern prüft die Box es noch einmal, einmal für dein
Beispielpasswort und einmal für den Namen jeder Person, und lehnt ein Skript ab,
das bei einer davon scheitert.

Eine Regel kann auch später scheitern, bei einem Passwort, das niemand probiert
hat. Dann lehnt die Box dieses Passwort ab und sagt, welche Regel stehen blieb.
Die vier Regeln, die jedes Passwort erfüllt, gehören nicht zum Skript und gelten
immer.

## Beispiele \{#examples}

**Beispiele** auf der Seite enthält diese Regeln, jede mit ihrem Code.

Schwerer zu erraten: mindestens 16 Zeichen, nicht der Anmeldename der Person,
keine häufigen Wörter, nicht das aktuelle Jahr.

Aus [The Password Game](https://neal.fun/password-game/) von Neal Agarwal:

| Regel | Was zählt |
| --- | --- |
| Die Ziffern ergeben zusammen 25 | Jede Ziffer von 0 bis 9, einzeln |
| Ein Monatsname | Auf Englisch, Slowakisch oder Deutsch |
| Eine römische Zahl | Die Großbuchstaben I, V, X, L, C, D und M |
| Römische Zahlen ergeben multipliziert 35 | Jede ununterbrochene Folge dieser Buchstaben ist eine Zahl, also ist `V-VII` 35 |
| Ein Sponsor | Pepsi, Starbucks oder Shell |
| Ein Element mit zwei Buchstaben | Geschrieben wie im Periodensystem, etwa `He` |
| Ordnungszahlen ergeben zusammen 200 | Jedes Element von links nach rechts. Zwei Buchstaben gehen vor, also ist `Co` Kobalt. |
| Der heutige Mond | Das Emoji der heutigen Mondphase, einen Tag davor oder danach |
| Ein Schaltjahr | Vier Ziffern hintereinander, ab 1000 |
| 🥚, 🏋️ und drei 🐛 | Das Emoji selbst |
| Ein Zuspruch | I am loved, I am worthy oder I am enough |
| Seine eigene Länge | Die Zahl der Zeichen, in Ziffern geschrieben |
| Eine Primzahl als Länge | Die Zahl der Zeichen ist eine Primzahl |
