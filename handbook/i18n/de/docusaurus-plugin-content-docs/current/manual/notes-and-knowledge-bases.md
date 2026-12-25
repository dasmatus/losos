---
title: Notizen und Wissensbasen
sidebar_position: 4.42
slug: /manual/notes-and-knowledge-bases
---

# Notizen und Wissensbasen

**Notizen** in [LosOS Cloud](losos-cloud) öffnet einen Ordner mit Notizen,
`.note`- und `.md`-Dateien, so, wie Obsidian einen Vault öffnet. Die Seite
listet die Notizen auf, die zuletzt geänderte oben, und in der Seitenleiste
stehen sie unter **Cloud**. Neben einer offenen Notiz stehen die Notizen,
die auf sie verlinken.
Ein Obsidian-Vault, der in LosOS Cloud synchronisiert wird, öffnet sich so,
wie er ist, mit seinen Links, Einbettungen, Tags und Canvases. Solange die
Box teilt und in einem Mesh ist, kannst du einen Ordner mit Notizen auch als
Wissensbasis veröffentlichen: eine Seite, die Leute im Browser lesen.

## Deine Notizen öffnen \{#open-your-notes}

- **Notizen** in der Seitenleiste öffnet den Ordner `Notes` in deinen
  Dateien. Er wird beim ersten Öffnen angelegt.
- Der Pfeil neben **Notizen** in der Seitenleiste klappt den Ordner dort
  auf: seinen Graph, seine Tags, seine Ordner und seine Notizen. Das geht
  auf jeder Seite der Box, eine Notiz lässt sich also von jeder Seite aus mit
  einem Klick öffnen.
- Klick in **Dateien** mit der rechten Maustaste auf einen Ordner und wähl
  **Als Notizen öffnen**.
- Klick in **Dateien** auf eine `.note`- oder `.md`-Datei. Sie öffnet sich
  in ihrem Vault:
  dem nächsten Ordner darüber, in dem ein Ordner `.obsidian` liegt, so wie
  Obsidian einen Vault findet, sonst in dem Ordner, in dem die Datei liegt.

## .note und .md \{#note-and-md}

Eine neue Notiz ist eine `.note`-Datei. Eine `.note` ist MDX: Markdown, das
auch Komponenten enthalten kann, geschrieben wie HTML-Tags. Diese kann eine
Notiz verwenden, dieselben wie die Dokumente in LosOS Office:

| Komponente | Was sie zeichnet |
| --- | --- |
| `<Callout type="tip" title="…">` | Einen Kasten in der Farbe seines Typs: `note`, `tip`, `important`, `warning` oder `caution` |
| `<Details summary="…">` | Einen Teil, der sich per Klick öffnet |
| `<Tabs>` mit `<Tab label="…">` | Teile, die nacheinander gelesen werden, jeder unter seinem Namen |
| `<Columns>` mit `<Column>` | Teile nebeneinander, auf dem Handy untereinander |
| `<Figure src="…" caption="…">` | Ein Bild mit nummerierter Beschriftung; ohne `src` eine Beschriftung um eine Tabelle oder Code |
| `<Ref to="…" />`, `<ListOfFigures />` | Die Nummer einer Abbildung als Link und eine Liste davon |
| `<TableOfContents />` | Die Überschriften der Notiz als Links |
| `<Table>`, `<Row>`, `<Cell>` | Eine Tabelle mit verbundenen Zellen und Beschriftung |
| `<Mention login="…" />`, `<Date value="2026-08-14" />` | Eine Person und ein Datum |
| `<Equation tex="…" />` | Mathematik in einer eigenen Zeile |

`<kbd>`, `<sub>`, `<sup>`, `<mark>`, `<u>`, `<s>`, `<small>`, `<abbr>` und
`<br />` funktionieren wie in HTML.

Eine Notiz führt nie Code aus. MDX würde einer Datei erlauben, JavaScript zu
enthalten, deshalb lehnt Notizen alles davon ab: Ausdrücke in `{…}`,
`import`- und `export`-Zeilen, `<script>`, Event-Handler wie `onClick`,
`javascript:`-Links und jeden Tag und jede Komponente, die nicht in der
Tabelle steht. Was in einer Notiz abgelehnt wurde, steht mit seiner Zeile über
ihr, und der Rest der Notiz wird gezeichnet. Eine
`.note`, die kein gültiges MDX ist, etwa mit einer nicht geschlossenen
Komponente, wird als Markdown gezeichnet, und die Zeile mit dem Fehler wird
angezeigt.

`.md`-Notizen bleiben Markdown und funktionieren wie bisher. **In .note
umwandeln** über einer `.md`-Notiz macht daraus eine `.note`, die sich
gleich liest: geschweifte und spitze Klammern, die MDX als Code lesen
würde, werden als Text geschrieben, und HTML-Kommentare werden zu
`%%Kommentaren%%`. Würden die Überschriften oder Links der Notiz anders
herauskommen, bleibt sie `.md`, und die Meldung nennt die Zeile.
`[[Links]]` nennen eine Notiz ohne Endung und funktionieren deshalb
weiter. Obsidian öffnet nur `.md`-Dateien, also lass Notizen, die du auch
in Obsidian bearbeitest, als `.md`.

## Eine Notiz lesen \{#reading-a-note}

![Notizen in LosOS Cloud mit der offenen Notiz Home: in der Seitenleiste unter Cloud die aufgeklappten Notizen mit Graph, Tags, Ordnern und Notizen; in der Mitte die Eigenschaften der Notiz, ein Callout, eine Checkliste This week und eine Tabelle Beds; rechts Lokaler Graph, Verlinkt hierher, Verlinkt auf, Noch nicht geschrieben und Gliederung.](@site/docs/img/notes-open-de.png)

Beide Arten von Markdown, die Leute schreiben, werden unterstützt, in
`.note`- wie in `.md`-Dateien:

- die von GitHub: Tabellen, Aufgabenlisten, ~~Durchstreichen~~, Fußnoten,
  Links, die mit `https://` beginnen, und Hinweise wie `> [!NOTE]`.
- die von Obsidian: `[[Links]]` auf andere Notizen, auch
  `[[Notiz|angezeigter Text]]`, `[[Notiz#Überschrift]]` und
  `[[Notiz#^Block]]`; `![[Einbettungen]]` einer Notiz, eines Teils davon
  oder eines Bildes; Callouts, auch einklappbare (`> [!tip]-`); `#Tags` und
  `#verschachtelte/Tags`; `==Hervorhebungen==`; `%%Kommentare%%`, die nicht
  angezeigt werden; Mathematik zwischen `$` und `$$`; und die Eigenschaften
  am Anfang einer Notiz.

Codeblöcke werden nach Sprache eingefärbt. Mermaid-Diagramme bleiben Code:
Um sie zu zeichnen, braucht es Styles, die die Seiten der Box nicht
erlauben.

Ein Link auf eine Notiz, die es noch nicht gibt, ist blasser. Klick darauf,
um die Notiz anzulegen. Hakst du eine Aufgabe ab, wird die Notiz mit dem
Haken gespeichert.

## Neben einer Notiz \{#beside-a-note}

- **Lokaler Graph**: die Notiz und die Notizen, auf die sie verlinkt oder
  die auf sie verlinken, ein bis drei Links entfernt. Klick auf einen Punkt,
  um diese Notiz zu öffnen.
- **Verlinkt hierher**: die Notizen, die auf diese verlinken.
- **Verlinkt auf** und **Noch nicht geschrieben**: wohin diese Notiz
  verlinkt.
- **Gliederung**: ihre Überschriften. Klick auf eine, um hinzuspringen.

## Bearbeiten, Mindmap und Graph \{#edit-mind-map-and-graph}

- **Bearbeiten** öffnet die Notiz in dem Editor, in den Leute gemeinsam
  schreiben (siehe
  [Teilen und gemeinsam bearbeiten](sharing-and-editing-together)), auf
  einem breiten Bildschirm mit der gezeichneten Notiz neben dem Text. Tipp
  `[[`, um eine Notiz zum Verlinken auszuwählen. Markier Wörter, im Editor
  oder beim Lesen, für
  [eine Leiste mit Aktionen](admin-pages#the-bar-over-a-selection) darüber.
- **Mindmap** zeichnet die Überschriften der Notiz und die Listen darunter
  als Äste. Klick auf den Ast einer Überschrift, um diesen Teil zu lesen.
- **Graph** unter **Notizen** in der Seitenleiste zeigt jede
  Notiz im Ordner und jeden Link zwischen ihnen. Schalter fügen Tags, Anhänge, Links
  auf noch nicht geschriebene Notizen und Notizen hinzu, auf die nichts
  verlinkt. Das Feld filtert nach Namen.

**Tags** unter **Notizen** in der Seitenleiste listet jeden Tag auf. Klick
auf einen, um seine Notizen zu sehen.

## Eine Notiz finden \{#find-a-note}

Die [Suche oben in der Seitenleiste](admin-pages#search) findet Notizen
nach Name, nach Alias und nach den Wörtern darin, von jeder Seite aus. Tipp
`#` und ein Wort, um einen Tag zu finden. Auf der Seite Notizen öffnet sie
sich mit den zuletzt geänderten Notizen und bietet auch an, was die Seite
kann, etwa **Neue Notiz** und **Graph aller Notizen**.

## Einen Ordner als Wissensbasis veröffentlichen \{#publish-a-folder-as-a-knowledge-base}

Wissensbasen brauchen eine Box, die teilt und in einem Mesh ist, wie Mail. Ohne beides fehlt der Menüpunkt und die Seiten sind aus.

1. Klick in **Dateien** mit der rechten Maustaste auf den Ordner und wähl
   **Als Wissensbasis veröffentlichen**.
2. Gib ihr einen Titel und wähl, wer sie lesen kann:
   - **Alle mit dem Link** lesen ohne Anmeldung, überall, wo die Box
     erreichbar ist: in ihrem Netzwerk und über ihren Edge, wenn sie einen
     hat.
   - **Leute auf dieser Box** melden sich zuerst mit LosOS Login an.
3. Drück **Veröffentlichen**. Das Fenster zeigt die Adresse der Seite, zum
   Beispiel `https://<name>.local/kb/kitchen-garden/`.

Die Seite wird aktualisiert, wenn sich der Ordner ändert: Eine Notiz, die du
änderst oder hinzufügst, erscheint dort sofort. Jede Notiz hat ihre eigene
Adresse, etwa `/kb/kitchen-garden/Tomatoes`. Leser bekommen dieselben Links,
Einbettungen, Suche, Graph und Mindmap, und nichts, womit sie die Notizen
ändern könnten.

Nicht auf der Seite:

- Notizen, deren Eigenschaften `publish: false` oder `private: true` sagen;
- Ordner, deren Name mit einem Punkt beginnt, darunter `.obsidian`;
- alles außerhalb des Ordners.

Um den Titel oder die Leser zu ändern, klick den Ordner wieder mit der
rechten Maustaste an und wähl **Wissensbasis**. **Nicht mehr
veröffentlichen** entfernt die Seite; die Notizen bleiben in deinen
Dateien.

Hört die Box auf zu teilen oder verlässt sie das Mesh, antwortet keine
Seite mehr. Sie kommen so zurück, wie sie waren, sobald die Box wieder in
einem Mesh teilt.
