---
title: Diagramme
sidebar_position: 7
mdx:
  format: md
---

# Diagramme

![Diagramme mit einem Flussdiagramm aus LosOS Cloud: links die Ebenen, in der Mitte die Fläche mit Karten, Pfeilen und Werkzeugleiste, rechts die Eigenschaften.](@site/docs/img/diagrams-de.png)

LosOS Diagrams ist eine Fläche für Flussdiagramme, Pläne, Mindmaps, Boards
und Netzwerkzeichnungen, geschrieben als Karten und Pfeile. Es speichert ein
Diagramm als eine gepackte Datei, `.canvasx`, mit den Bildern darin. Es
öffnet und speichert auch `.canvas`, die JSON-Canvas-Dateien von Obsidian
Canvas. Es ist ein Bildschirm der
Admin-Oberfläche unter `/diagrams`, in der Seitenleiste unter **Diagramme**,
und füllt das Fenster: oben eine Leiste, links die Ebenen, in der Mitte die
Fläche mit den Werkzeugen an ihrem unteren Rand, rechts die Eigenschaften. Wie
der Rest der Admin-Oberfläche antwortet es nur im lokalen Netz. Die alte
Adresse `/lab/` leitet dich zur neuen weiter.

## Die Fläche

- **Bewegen.** Die Fläche hat keine Ränder. Scroll oder halte die
  Leertaste und zieh, um sie zu verschieben; zoome mit zwei Fingern oder
  Strg und Mausrad. Shift+1 zeigt das ganze Diagramm, Shift+2 die Auswahl,
  Shift+0 geht zurück auf 100 %. In der oberen Leiste zoomen Minus und
  Plus heraus und hinein, und die Prozentzahl dazwischen zeigt das ganze
  Diagramm.
- **Werkzeuge.** Die Leiste am unteren Rand der Fläche bestimmt, was ein Klick
  tut: **Auswählen** (V), **Ansicht verschieben** (H), **Text** (T), **Notiz**
  (N), **Formen** (R), **Rahmen** (G) für eine Gruppe, **Webseite** (L),
  **Datei aus LosOS Cloud**, **Gerät**, **Maschine** und **Vorlage**. Ein
  Werkzeug bleibt für eine Karte ausgewählt; Escape hebt die Auswahl auf. Ein
  Doppelklick auf leere Fläche macht eine Textkarte.
- **Karten.** Der Text einer Karte ist Markdown: Überschriften, Listen und
  Aufgabenlisten, Zitate und Hinweise, Code, Links, `**fett**`,
  `*kursiv*`, `~~durchgestrichen~~` und `==markiert==`. Doppelklick oder
  Enter, um in eine Karte zu schreiben; Escape oder ein Klick daneben
  beendet es. Die Formen sind Pille, Raute, Parallelogramm, Kreis,
  Prozess, Dokument, Datenbank, Sechseck und Wolke.
- **@-Markierungen.** Tipp `@` in eine Karte für eine Liste der Leute auf
  der Box und der Dateien in deiner LosOS Cloud. Eine Person kommt als ihr
  Anmeldename hinein, `@eva`, und die Karte zeigt sie mit ihrem Bild. Eine
  Datei kommt als Link hinein, der ein Diagramm in Diagrams und jede
  andere Datei in LosOS Cloud öffnet. Obsidian liest beides als einfachen
  Text und Link.
- **Auswählen und verschieben.** Klick eine Karte, um sie auszuwählen,
  Shift-Klick fügt eine hinzu, oder zieh einen Rahmen um mehrere.
  Ausgewählte Karten bewegen sich zusammen und zeigen acht Griffe für die
  Größe. Beim Verschieben rasten Kanten und Mitte einer Karte an denen der
  anderen ein, und eine Linie zeigt woran; mit Alt bewegt sie sich frei.
  Die Pfeiltasten schieben um einen Punkt, mit Shift um zehn.
- **Pfeile.** Fahr über eine Karte und zieh vom Punkt an einer Seite auf
  eine andere Karte, oder auf leere Fläche für eine neue Karte dort. Ein
  Pfeil hat eine Beschriftung, eine Farbe, einen Verlauf (Bogen, gerade
  oder rechtwinklig), eine durchgezogene, gepunktete oder gestrichelte
  Linie und eine Spitze an jedem Ende. Für einen Pfeil in beide
  Richtungen klick ihn an und wähl in der Leiste darüber **Richtung** und
  **Beide Richtungen**.
- **Ebenen.** Die linke Leiste listet jede Karte, die oberste zuerst, mit
  den Karten einer Gruppe darunter. Ein Klick wählt eine Karte aus, ein
  Doppelklick schreibt hinein.
- **Eigenschaften.** Die rechte Leiste zeigt, was ausgewählt ist: Lage und
  Größe einer Karte, Füllfarbe, Form, Rand und Textausrichtung, das
  Aussehen eines Pfeils, oder, wenn nichts ausgewählt ist, den Namen des
  Diagramms. Sechs Farben folgen dem hellen und dunklen Design, oder wähl
  eine beliebige Farbe. Sie richtet auch mehrere Karten aus, verteilt sie
  und holt sie nach vorne oder schickt sie nach hinten.
- **Gruppen.** Eine Gruppe ist ein beschrifteter Rahmen; Karten darin
  bewegen sich mit ihr. Strg+G gruppiert die Auswahl, Strg+Shift+G löst
  die Gruppe auf. Zum Umbenennen klick doppelt auf den Namen der Gruppe,
  oder wähl die Gruppe aus und ändere **Name** rechts im Bereich.
- **Tasten und Zwischenablage.** Strg+Z und Strg+Shift+Z machen jede
  Änderung rückgängig und wiederholen sie, Strg+A wählt alles, Strg+C,
  Strg+X und Strg+V kopieren, schneiden aus und fügen ein als JSON Canvas
  (Karten lassen sich also auch in Obsidian einfügen), Strg+D dupliziert
  und Entf löscht. Eine Leiste über der Auswahl bietet die
  wahrscheinlichsten nächsten Schritte an (siehe
  [die Leiste über einer Auswahl](../manual/admin-pages#the-bar-over-a-selection)).
- **Vorlagen.** Ein Flussdiagramm, eine Dienstarchitektur, eine Mindmap,
  ein Board und ein Heimnetz, abgelegt, wo du klickst.

Formen, Ränder, Textausrichtung, Linienarten und Pfeilspitzen werden als
`styleAttributes` mit den Namen geschrieben, die das Plugin Advanced Canvas
für Obsidian benutzt. Schlüssel, die Diagrams nicht kennt, am Dokument,
an einer Karte oder einem Pfeil, bleiben beim nächsten Speichern, wie sie
waren. Das gilt auch für eine ganze Karte oder einen Pfeil, den Diagrams
nicht zeichnen kann: Diagrams sagt, wie viele es nicht anzeigt.

## Dateien {#files}

**Datei** in der oberen Leiste beginnt ein neues Diagramm, öffnet und
speichert Diagramme auf deinem Rechner und exportiert das Bild als SVG oder
PNG. Mit LosOS Cloud auf der Box öffnet und speichert es Diagramme auch dort.
In LosOS Cloud legt **Neu** und dann **Neues Diagramm** im offenen Ordner
`Unbenanntes Diagramm.canvasx` an, und ein Klick auf ein Diagramm öffnet es
in Diagrams. Das Zurückspeichern nennt die Version, die es gelesen hat: Hat
sich die Datei inzwischen geändert, wird das Speichern abgelehnt und nichts
überschrieben. Strg+S speichert dorthin, woher das Diagramm kam. Ein
Diagramm, das nicht in LosOS Cloud liegt, behält der Browser, bis du ein
anderes beginnst oder öffnest, und **Vorheriges zurückholen** bringt es danach
noch ein paar Sekunden lang zurück. Die Bilder in einer `.canvasx`, die du von
deinem Rechner geöffnet hast, behält der Browser nicht. Speichere so ein
Diagramm, bevor du die Seite schließt.

Ein Diagramm ist eine von zwei Arten von Datei:

- **`.canvasx`** speichert Diagrams, wenn du nichts anderes wählst: eine
  gepackte Datei, aufgebaut wie die [gepackten Dokumente von
  Office](../manual/office#packed-documents). Sie enthält das Diagramm als
  JSON Canvas (`document.canvas`), eine `manifest.json`, eine Datei
  `mimetype` und unter `media/` die Bilder auf den Karten und hinter den
  Gruppen. Wer die Datei verschiebt, teilt oder sichert, hat die Bilder darin.
- **`.canvas`** ist das Diagramm allein, wie Obsidian es liest. Seine Bilder
  bleiben eigene Dateien. **Als .canvas herunterladen** im Menü **Datei**
  erzeugt eine, und eine geöffnete `.canvas`-Datei wird wieder als `.canvas`
  gespeichert.

Gepackt werden nur Bilder. Eine Karte mit einer Notiz oder einer anderen
Datei behält ihren Link auf diese Datei in LosOS Cloud. Die Box packt
höchstens 48 MiB Bilder aus LosOS Cloud in ein Diagramm; was darüber
hinausgeht, bleibt ein Link. Das Packen und Öffnen von `.canvasx` übernimmt
LosOS Cloud, ohne LosOS Cloud lädt Diagrams also `.canvas` herunter.

Auf der Box legt `losos-office --pack plan.canvas` daneben `plan.canvasx` an,
und `losos-office --unpack plan.canvasx` macht daraus wieder eine
`.canvas`-Datei mit ihren Bildern in einem Ordner `media`. Keines von beiden
überschreibt eine Datei.

Lässt sich eine Datei nicht lesen, sagt Diagrams das anstelle der Fläche
und schreibt nichts in sie.

## Gemeinsam bearbeiten

Ein Diagramm aus LosOS Cloud ist live: Öffne dieselbe Datei in einem
anderen Tab oder auf einem anderen Rechner, und alle bearbeiten ein
Diagramm. LosOS Cloud hält es im selben Live-Raum wie eine Textdatei und
schreibt jede Änderung einen Moment später in die Datei, also gibt es
nichts zu speichern. Ein Bild, das du in eine `.canvasx` einfügst, kommt sofort
in die Datei. Die Profilbilder aller, die es offen haben, stehen in
der oberen Leiste. Der Zeiger jeder Person bewegt sich auf der Fläche der
anderen, mit ihrem Profilbild und Namen daneben, und ihre Auswahl ist in
ihrer Farbe umrandet. Eine Person von einer anderen Box zeigt ihre
Initialen statt des Bildes, weil die Seite Bilder nur von ihrer eigenen
Box lädt. Rückgängig nimmt deine eigenen Änderungen zurück, nicht die
anderer.

Teil eine `.canvas`-Datei mit jemandem auf einer anderen Box, und sie
öffnet sich in Diagrams aus **Mit dir geteilt**, im selben Raum. Eine
Freigabe nur zum Lesen zeigt das Diagramm und nimmt keine Änderung an.
Ändern zwei die Datei im selben Moment, bleiben beide Änderungen.

## Geräte und Maschinen

- **Geräte.** Eine Box, eine lokale oder offizielle Edge, ein Laptop, ein
  Router, ein Switch, ein WLAN-Zugangspunkt oder das Internet: eine Karte
  mit Symbol und Namen des Geräts, geschrieben als Textkarte mit
  `losos.device`, damit Obsidian ihre Worte zeigt. Pfeile zwischen Geräten
  sind einfache Pfeile.
- **Maschinen.** **Maschine** listet die virtuellen Maschinen, die diese
  Box im Mesh bestellt hat. Leg eine ab, und ihre Karte zeigt jede Kopie
  und was sie tut, alle 20 Sekunden neu gelesen; die Eigenschaften
  verlinken auf die Seite Maschinen. Eine Karte kann auch eine Maschine aus
  einem Image planen. Einer Box, die ihre Platte nicht mit dem Mesh teilt,
  werden keine Maschinen angeboten.

## Wie es gebaut ist

Diagrams ist Teil der Admin-Oberfläche: `src/lab/app.tsx` ist der
Bildschirm, ein eigener Teil des Codes, der beim ersten Öffnen geladen
wird, gebaut aus denselben Komponenten, Farben, Symbolen und Sprachen wie
jede Seite. Das Dokument, seine Änderungen, Rückgängig und die Vorlagen
sind ein Rust-Crate, `admin-ui/lab/core` (`losos-lab-core`), das nix vor
dem Bau der Admin-Oberfläche für wasm32 baut. Die Content Security Policy
der Admin-Seite enthält `'wasm-unsafe-eval'`, damit der Browser es
kompilieren darf; das erlaubt einer Seite, WebAssembly zu kompilieren, und
nichts weiter, und Skripte kommen weiter nur aus den eigenen Dateien der
Box. Die Seite zeichnet die Fläche als SVG.

## Es ändern

- Die Seite liegt in `admin-ui/app/src/lab/`: `stage/` zeichnet die Fläche
  und verarbeitet Zeiger und Tasten, `panels/` enthält die Leisten,
  `ops/` was jede Aktion tut, und `live/` den gemeinsamen Raum und die
  Zeiger. `bun run lab:core` baut den Kern nach `src/lab/core-pkg/` (in
  gitignore; braucht cargo mit dem Ziel `wasm32-unknown-unknown` und
  `wasm-bindgen` 0.2.127), danach liefert `bun run dev` die Seite unter
  `/diagrams` aus.
- `tests/diagrams.browser.ts` prüft die Fläche unter der eigenen Policy der
  Seite (Karten, Pfeile, Einrasten, Gruppen, Rückgängig, eine
  Obsidian-Datei, die Bilder), `tests/diagrams-files.browser.ts` die
  Dateien und LosOS Cloud,
  `tests/diagrams-address.browser.ts` eine in LosOS Cloud gewählte Datei
  und eine unlesbare und `tests/diagrams-live.browser.ts` zwei Leute
  in einem Raum. `nix/tests/diagrams.nix` startet eine Box und macht die
  Bildschirmfotos, und `nix/tests/diagrams-together.nix` startet zwei
  Boxen, teilt ein Diagramm von einer zur anderen und lässt beide darin
  zeichnen.
- Die Schnittstelle des Kerns beschreibt `admin-ui/lab/core/README.md`.
