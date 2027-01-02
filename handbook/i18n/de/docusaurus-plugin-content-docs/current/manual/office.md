---
title: Office-Dokumente
sidebar_position: 4.6
slug: /manual/office
---

# Office-Dokumente

![Dokumente, die Liste von LosOS Office: die Dokumente im LosOS-Office-Ordner der Box, mit letzter Änderung und Größe.](@site/docs/img/office-de.png)

LosOS Office öffnet Dokumente im Browser und speichert sie zurück auf der
Box. Geschrieben werden sie in den eigenen Formaten der Box: Markdown
(`.md`), LosOS-Office-Dokumente (`.paper`) und Präsentationen (`.slides`).
Mehrere Personen können gleichzeitig in einem Dokument arbeiten, und jede
sieht, wo die anderen gerade schreiben. Die Editoren sind LosOS' eigene und
laufen auf der Box selbst. Die Dokumente verlassen sie nie.

An Ort und Stelle bearbeitet es diese Typen:

| Art | Typen |
|---|---|
| Text | `.md`, `.markdown`, `.paper` |
| Präsentationen | `.slides` |

Ältere Microsoft- und OpenDocument-Formate werden nicht an Ort und Stelle
bearbeitet. Beim Öffnen bietet es an, sie in eine native Kopie zu
importieren: `.odt`, `.docx`, `.docm`, `.dotx`, `.txt`,
`.ods`, `.xlsx`, `.xlsm`, `.xlsb` und `.csv` werden ein
`.paper`-Dokument, `.odp`, `.pptx`, `.pptm`, `.ppsx` und `.odg`
werden eine `.slides`-Präsentation. Der Import behält Text, Überschriften,
Listen, Tabellen und Bilder, soweit er sie lesen kann; die Originaldatei
bleibt, wie sie ist.

PDF-Dateien zeigt es an, ohne sie zu ändern; Visio-Zeichnungen und Apples
Pages-, Numbers- und Keynote-Dateien öffnet Office nicht.

Makros in `.docm`-, `.xlsm`- und `.pptm`-Dateien laufen nie: Der Import
liest nur Text und Struktur des Dokuments, und die Box hat keine alte
Office-Engine, die sie ausführen könnte.

## Einschalten \{#turning-it-on}

Nichts muss eingeschaltet werden: Die nativen Editoren gehören zur Web-App
der Box und laufen, sobald du dich anmeldest. Einen eigenen Dienst
`losos-office` gibt es nur für die eigenständige Ordneransicht weiter unten:
Setze `losos.office.folder` und schalte `losos.office.enable` unter
**Einstellungen → Erweitert** ein, um ihn laufen zu lassen.

## Ein Dokument öffnen \{#opening-a-document}

Klick in LosOS Cloud auf den Namen eines Dokuments. Es öffnet sich in LosOS
Office über die ganze Breite der Seite, unter der oberen Leiste der Box,
unter `/cloud/office/` mit der Nummer der Datei. Die Adresse kannst du dir
also als Lesezeichen speichern oder jemandem schicken, der die Datei auch
öffnen darf.

Über dem Dokument liegen zwei Leisten, gezeichnet wie der Rest von LosOS.
Die erste hat eine Zurück-Schaltfläche, den Namen des Dokuments und ob deine
Änderungen schon auf der Box gespeichert sind, die Leute, die mit dir im
Dokument sind, den Zoom, **Als PDF herunterladen** und **Speichern**. Die
zweite hat die am häufigsten benutzten Werkzeuge: Rückgängig und Wiederholen,
Absatzvorlage und Schriftgröße, fett, kursiv, unterstrichen, Listen,
Ausrichtung, Links, Tabellen und Kommentare. Eine Präsentation bekommt neue
Folien und **Präsentieren**. Alles andere steht im Rechtsklick-Menü des
Dokuments.

Die Leisten folgen dem hellen oder dunklen Design der Box. Die Seiten eines
Dokuments bleiben in beiden weiß, so wie sie gedruckt werden. Ein Dokument,
das du nur lesen darfst, öffnet sich mit dem Hinweis **Nur lesen** und ohne
Formatleiste. Der Editor funktioniert unter der https-Adresse der Box,
derselben, die LosOS Login nutzt; eine über http geöffnete Seite wechselt
zuerst selbst dorthin.

Der Editor speichert während der Arbeit und wenn du gehst, und
**Speichern** schreibt deine Änderungen sofort. In LosOS Cloud behält jedes
Speichern den vorigen Inhalt als Version der Datei, und die Sync-Apps auf
deinen Computern laden den neuen herunter.

![Ein Textdokument, geöffnet in LosOS Office: darüber die Leisten der Box mit der Zurück-Schaltfläche, dem Namen, dem Zoom, Als PDF herunterladen und Speichern, darunter die Formatierungsleiste.](@site/docs/img/office-document-de.png)

### Eigene Dokumente und Präsentationen

Die eigenen Dateien `.paper` und `.slides` öffnen sich im Editor, den die Box zeichnet. Eine Leiste über der Seite hat jedes Werkzeug einmal: Rückgängig, Wiederholen und Suchen, die Absatzvorlage, fett, kursiv und die anderen Auszeichnungen, Listen, das Menü **Einfügen** (eine Tabelle, ein Bild, ein Diagramm, eine Formel, eine Hinweisbox, ein Seitenumbruch, eine Fußnote, ein Kommentar oder Sprechernotizen), die Seiteneinrichtung oder das Folienlayout, die Bereiche für Kommentare und Folien und den Zoom. Drucken, PDF-Export und Präsentieren stehen neben dem Namen des Dokuments. Solange ein Dokument offen ist, listet die Befehlspalette (**Strg Umschalt P**) dieselben Aktionen und einige, die die Leiste auslässt, etwa Suchen und Ersetzen oder eine Folie verschieben.

Um eine Stelle zu kommentieren, markiere sie, drücke in der Leiste darüber **Kommentar**, schreibe den Kommentar und drücke Enter. In einem Dokument geht der Kommentar auch in den Raum des Dokuments in LosOS Chat, mit einem Link zurück zur Stelle. Der Bereich **Kommentare** neben der Seite listet alle Kommentare; **Erledigt** entfernt einen, sobald er geklärt ist.

**Veröffentlichen** neben dem Namen des Dokuments stellt ein Dokument in deinen Blog oder eröffnet damit ein Thema im Forum. Die erste Überschrift wird zum Titel, den du vorher noch ändern kannst.

**Strg F** findet Wörter auf der Seite. Die Leiste zählt die Treffer, wechselt zum vorherigen oder nächsten und ersetzt einen oder alle. Treffer werden auf der Seite markiert, aber nicht in die Datei geschrieben. Eine Leiste unten zählt Wörter, Zeichen und Seiten oder Folien und zeigt den aktuellen Zoom. Der Zoom läuft von 50 % bis 200 %, die Seite behält ihre Proportionen.

Markierter Text bekommt eine kleine Leiste wie in Notizen: Formatierung, Links, Erwähnungen, Kopieren und **KI fragen** auf der Box, deren Antwort die Auswahl ersetzen kann. KI fragen in LosOS Office ist die KI-Funktion, die funktioniert; sie erscheint, sobald der Hauptschalter unter [Einstellungen → KI](./ai.md) aus ist. Rechtsklick auf die Seite bietet dieselben Aktionen sowie Suchen, Seiteneinrichtung und Drucken. **Strg /** öffnet die Tastenkürzel. **Strg Alt 1** bis **Strg Alt 4** erzeugen Überschriften, **Strg 0** Fließtext, **Strg Shift 7** und **Strg Shift 8** Listen, **Strg H** Suchen und Ersetzen, **Strg M** eine neue Folie, **Strg Shift D** ihre Kopie und **F** im Folienbereich startet die Präsentation.

In einer Präsentation klickst du mit der rechten Maustaste auf eine Folie im Bereich, um eine neue anzulegen, sie zu duplizieren, nach oben oder unten zu verschieben oder zu löschen. Die Auswahl unter Format ändert die Folie, in der der Cursor steht. **Präsentieren** füllt den Bildschirm mit der aktuellen Folie und sonst nichts.

Mit einem zweiten Bildschirm kommen die Folien auf den größeren, und die Referentenansicht bleibt auf dem anderen: diese und die nächste Folie, deine Notizen und die Zeit. Beim ersten Mal fragt der Browser, ob LosOS deine Bildschirme sehen darf; wähle **Zulassen**. Klicke in die Referentenansicht, um die Folien aus ihrem Fenster zu wechseln. Auf manchen Linux-Desktops (unter Wayland, zum Beispiel Hyprland) darf ein Browser den Bildschirm nicht wählen. Dort öffnen sich die Folien in einem eigenen Fenster: Schiebe es auf den anderen Bildschirm und klicke es einmal an. In Firefox und Safari öffnest du dieses Fenster beim Präsentieren mit **P**. Die LosOS-App auf einem Computer braucht nichts davon: Sie bringt die Folien von selbst auf den anderen Bildschirm.

Mit einem Bildschirm zeigt **N** die nächste Folie, deine Notizen und die Zeit, und **N** blendet sie wieder aus.

### Diagramme

**Einfügen → Diagramm** setzt ein Balkendiagramm mit Beispielwerten auf die Seite. Wähle es aus, und die Leiste unter dem Menüband bearbeitet es: **Werte** sind ein Eintrag pro Beschriftung, `Jan: 4; Feb: 7; Mär: 5`, mit mehreren Zahlen pro Beschriftung für mehrere Reihen (`Jan: 4 6`) und ihren Namen in **Namen der Reihen** (`Laden; Web`). **Diagramm** wählt Balken, Linie, Fläche, Kreis oder Ring. Ein Dezimalkomma gilt wie ein Punkt.

Ein Diagramm erscheint mit einer Animation, wenn es auf dem Bildschirm erscheint, und in einer Präsentation jedes Mal, wenn seine Folie gezeigt wird. Änderst du seine Werte, zeigt eine Animation den Übergang zu den neuen. Wenn in deinem System weniger Bewegung eingestellt ist, erscheint das Diagramm fertig und nichts bewegt sich. Das HTML des Dokuments von der Box enthält das fertige Diagramm, also erscheint es auch ohne Skripte und im Export.

In der Datei ist es eine Zeile:

```mdx
<Chart type="bar" data="Jan: 4 3; Feb: 7 5" series="Laden; Web" title="Umsatz nach Monat" />
```

### Nummerierte Abbildungen und Querverweise

Ein Bild, Diagramm oder eine Tabelle mit Beschriftung bekommt eine Nummer: **Abbildung 1**, **Tabelle 1** und bei Code **Listing 1**. Die Nummern folgen der Reihenfolge auf der Seite und ändern sich von selbst, wenn etwas verschoben wird. In einem englischen Dokument heißen sie **Figure 1** und **Table 1**, in einem slowakischen **Obr. 1** und **Tabuľka 1** (die Sprache des Dokuments ist `lang` in seinen Eigenschaften).

**Einfügen → Nummerierte Abbildung** legt eine Beschriftung um die Tabelle oder den Codeblock, in dem der Cursor steht, oder um die markierten Absätze. Die Beschriftung steht unter einem Bild und über einer Tabelle oder Code. Geben Sie ihr in der Leiste unter der Werkzeugleiste einen **Namen für Verweise**, und **Einfügen → Querverweis** schreibt ihre Nummer als Link in den Text, immer aktuell. **Einfügen → Abbildungsverzeichnis** und **Tabellenverzeichnis** listen alle nummerierten Einträge mit Beschriftung.

In der Datei sind es Komponenten:

```mdx
Siehe <Ref to="ports" />.

<Figure caption="Ports, die die Box öffnet" id="ports">

| Port | Dienst |
| --- | --- |
| 443 | nginx |

</Figure>

<ListOfFigures kind="table" title="Tabellen" />
```

GitHubs Markdown funktioniert so, wie es geschrieben ist: Tabellen, Aufgabenlisten (ein Klick hakt das Kästchen ab), ~~Durchgestrichenes~~, Fußnoten, Codeblöcke und Adressen wie `https://…` oder `name@host`, die beim Tippen zu Links werden.

### Fußnoten und PDF

**Einfügen → Fußnote** zitiert eine Quelle. Das Zitat ist eine kleine hochgestellte Zahl, und der Text der Fußnote steht unten auf der Seite unter einem kurzen Strich, so wie slowakische Arbeiten sie setzen („pod čiarou“). Die Fußnoten sind durch das ganze Dokument in der Reihenfolge der Zitate nummeriert. Eine Quelle, die zweimal zitiert wird, bekommt zwei Nummern, und ihre Fußnote steht unter der zweiten noch einmal, sodass jede Seite die Fußnoten ihrer eigenen Zitate enthält. Auf dem Bildschirm stehen die Fußnoten am Ende des Dokuments unter demselben Strich und mit denselben Nummern; jede nennt die Nummern, die sie zitieren.

In der Datei ist ein Zitat eine Fußnote wie bei GitHub:

```mdx
LosOS hält das Wurzelverzeichnis im Speicher.[^handbuch]

[^handbuch]: LosOS-Handbuch. Impermanence. https://losos.dasmat.us/
```

**Als PDF exportieren** neben **Drucken** setzt das Dokument auf der Box mit echten Seiten: Seitengröße und Ränder aus **Seite einrichten**, jede Fußnote unten auf der Seite, die sie zitiert, und das Inhaltsverzeichnis mit der Seitenzahl jeder Überschrift. Bilder neben dem Dokument oder in einem gepackten Dokument kommen hinein; Bilder von anderen Seiten werden weggelassen. Das PDF macht WeasyPrint auf der Box, ohne Netzwerk, und es lädt unter dem Namen des Dokuments mit `.pdf` herunter. **Drucken** bleibt der Druck des Browsers, mit den Fußnoten am Ende.

### Vorlagen und das Aussehen der Seite

Das Aussehen eines Dokuments steht in seinen Eigenschaften am Anfang der Datei: die Ränder auf jeder Seite, Schrift und Schriftgröße, Zeilenabstand, Blocksatz oder linksbündiger Text, Einzug, die Stelle der Seitenzahl, ein Titelblatt und nummerierte Kapitel. **Neue Vorlage** legt eine `.tmplt`-Datei mit Titelblatt, Seitenumbruch und erstem Kapitel an. Alles vor dem ersten Seitenumbruch ist das Titelblatt: zentriert, seine Überschrift die größte Zeile und ohne Seitenzahl, wie viele Zeilen es auch bekommt.

```mdx
---
template: stn-01-6910
headings:
  numbered: true
---
```

`template` nennt ein in LosOS Office eingebautes Aussehen (`stn-01-6910`, die slowakischen Regeln für Schriftstücke) oder eine Vorlagendatei in LosOS Cloud, über einen Pfad ab dem Ordner des Dokuments oder, mit führendem `/`, ab ganz oben. Die Eigenschaften der Vorlage gelten zuerst, die des Dokuments haben Vorrang, so behält ein Dokument die Ränder der Vorlage und ändert nur die Schrift. Ein Rechtsklick auf eine Vorlage und **Neues Dokument aus Vorlage** legt daneben ein Dokument an, das sie nennt. Derselbe Punkt steht in der Leiste, die bei einer ausgewählten Vorlage erscheint, eine offene Vorlage hat **Neues Dokument aus dieser Vorlage** in ihrer Werkzeugleiste und in der Befehlspalette, und das Menü **Neu** in LosOS Cloud listet die Vorlagen im offenen Ordner und im obersten Ordner `Templates`. Das neue Dokument ist gepackt (`.paperx`), beginnt mit dem Text der Vorlage und übernimmt ihre übrigen Eigenschaften, etwa die Sprache, während sein Aussehen weiter der Vorlage folgt. Aus einer Vorlage werden nur diese Eigenschaften gelesen; eine Vorlage kann kein Stylesheet und kein Skript hinzufügen.

| Eigenschaft | Werte |
| --- | --- |
| `page.margins` | `top`, `right`, `bottom`, `left` in mm, zum Beispiel `25mm` |
| `page.font`, `page.fontSize`, `page.lineSpacing` | ein Schriftname, `12pt`, `1`, `1.5` oder `2` |
| `page.align` | `left` oder `justify` |
| `page.paragraph` | `indent` und `spacing`, zum Beispiel `12.5mm` und `6pt` |
| `page.numbers` | `none`, `bottom-center`, `bottom-center-dashed`, `bottom-right`, `top-center` oder `top-right` |
| `page.titlePage`, `page.firstPageNumber` | `true` oder `false` |
| `headings` | `numbered`, `sizes` (etwa `[16pt, 14pt, 12pt]`), `center`, `bold` und `pageBreakBefore`, die letzte Ebene, für die sie gelten |

Ein Inhaltsverzeichnis lässt das Titelblatt aus und beginnt bei den Kapiteln, mit ihren Nummern, wenn sie nummeriert sind.

### Issues und Boards aus Repos

Ein Dokument oder eine Präsentation kann Issues aus [LosOS Repos](issues.md) so zeigen, wie sie gerade sind. **Einfügen → Issue** öffnet eine Suche über die Issues, die du sehen darfst: Tippe ein paar Wörter oder einen Schlüssel, grenze nach Projekt, Status, Person oder Label ein und wähle eines aus. **Einfügen → Issue-Board** nimmt dieselben Filter und fügt alle passenden Issues ein, als Liste oder als eine Spalte je Status, mit einem eigenen Titel. Wähle eines auf der Seite aus, und **Ändern…** in der Leiste unter der Werkzeugleiste öffnet die Suche wieder.

Beide bleiben aktuell. Die Seite liest sie jede halbe Minute neu und immer, wenn du zu ihr zurückkehrst, sodass ein in Repos geänderter Status, Titel oder ein Label ohne erneutes Öffnen erscheint. Jede Person sieht sie so, wie Repos es ihr erlaubt: Ein Issue, das du nicht sehen darfst, zeigt seinen Schlüssel und **Nicht verfügbar** und sonst nichts, und ein Board lässt solche Issues weg. Eine Kopie ohne Skript, etwa ein Ausdruck oder ein Export, enthält stattdessen einen Link auf das Issue oder die gefilterte Liste.

In der Datei sind es selbstschließende Elemente:

```mdx
Wir warten auf <Issue id="LOS-12" />.

<Board project="LOS" state="open" assignee="me" label="bug" layout="board" title="Meine Bugs" />
```

`state` nimmt `open`, `closed`, `backlog`, `unstarted`, `started`, `done` und `canceled`; `assignee` nimmt Anmeldenamen, `me` und `none`; `project`, `state`, `assignee` und `label` nehmen mehrere Werte, durch Kommas getrennt. `q` behält Suchwörter, und `limit` legt fest, wie viele Issues das Board höchstens zeigt (standardmäßig 50).

## Gemeinsam arbeiten \{#working-together}

Wenn eine zweite Person dasselbe Dokument öffnet, seid ihr beide in
derselben Kopie. Jede sieht den Cursor und den Namen der anderen, und jede
Änderung erscheint auf dem anderen Bildschirm, sobald sie gemacht ist.
Die Gesichter oben zeigen, wer es geöffnet hat, jedes mit einem Rand in der
Farbe des Cursors dieser Person. Niemand wartet, bis jemand fertig ist, und ein Speichern behält die
Änderungen aller.

## Markdown-Dokumente und Präsentationen \{#markdown-documents-and-presentations}

**Neues Dokument** und **Neue Präsentation** im Menü **Neu** von LosOS
Cloud legen in dem Ordner, in dem du gerade bist, eine Markdown-Datei mit
dem Namen *Unbenanntes Dokument* oder *Unbenannte Präsentation* an und
öffnen sie in LosOS Office. Klick oben auf den Namen, um ihn zu ändern.
Markdown-Dateien gehören LosOS selbst, sie öffnen sich also wie jedes andere
Dokument, und jede `.md`-Datei bietet im Rechtsklickmenü **In
LosOS Office öffnen** an. **Neues Arbeitsbuch** im selben Menü öffnet ein
Arbeitsbuch in LosOS Sheets.

Die Leiste über dem Text hat einen Knopf für alles, was Markdown schreiben
kann, in der Form, die GitHub und Obsidian beide lesen: Überschriften,
fett, kursiv, durchgestrichen, hervorgehoben, Code, tief- und hochgestellt,
Tasten, versteckte Kommentare, Aufzählungen, nummerierte Listen und
Aufgabenlisten, Zitate, Codeblöcke, Formeln in der Zeile oder für sich,
Tabellen, eingeklappte Abschnitte, Trennlinien, Hinweisboxen, Links,
Bilder, Links auf Notizen und eingebettete Notizen, Tags, Sprungziele für
Blöcke, Fußnoten und Eigenschaften. Markier zuerst etwas Text, dann setzt
der Knopf die Auszeichnung; ein zweiter Druck nimmt sie wieder weg. **Strg
B**, **Strg I**, **Strg K** und **Strg E** gehen auch. Über markiertem Text
erscheint außerdem eine kleine Leiste mit den häufigsten Auszeichnungen,
Links, Erwähnungen und **KI fragen**; siehe
[die Leiste über einer Auswahl](admin-pages#the-bar-over-a-selection).

Ein Dokument schreibst du links und liest es rechts, so gezeichnet wie in
Notizen. **Schreiben** und **Lesen** geben einer Seite die ganze Breite.
Links auf andere Notizen und Bilder werden im selben Ordner gesucht oder im
Obsidian-Vault, in dem die Datei liegt. Geschrieben wird gemeinsam wie in
jeder Textdatei von LosOS Cloud: alle in der Datei tippen zusammen, und die
Box speichert kurz nachdem das Tippen aufhört.

![Der Markdown-Editor mit der geöffneten Notiz Garden notes: oben die Formatierungsleiste, links der Markdown-Text, rechts dieselbe Notiz so dargestellt, wie sie gelesen wird, darüber die Schaltflächen Schreiben, Beides und Lesen.](@site/docs/img/office-markdown-de.png)

Eine Präsentation ist eine Markdown-Datei mit `slides: true` in den
Eigenschaften. Jede Zeile `---` beginnt eine neue Folie. Jede Folie ist
gleich aufgebaut: der Text in der Mitte, zentriert, und die Bilder rechts.
Links stehen die Folien untereinander, rechts siehst du die Folie, in der
der Cursor steht, so wie sie aussehen wird. **Präsentieren** zeigt sie im
Vollbild; die Pfeiltasten, die Leertaste und Bild ab gehen weiter, Escape
beendet sie. Der PDF-Knopf druckt ein Dokument als Seiten und eine Präsentation
mit einer Folie pro Seite.

![Eine Präsentation in Office: links die Folien, in der Mitte das Markdown, rechts die aktuelle Folie und der Knopf Präsentieren](@site/docs/img/office-slides-de.png)

## Gepackte Dokumente \{#packed-documents}

Ein Dokument, eine Präsentation oder eine Vorlage lässt sich auch als **eine
gepackte Datei** halten: `.paperx`, `.slidesx` oder `.tmpltx`. Es ist dasselbe
Dokument wie das einfache `.paper`, `.slides` oder `.tmplt`, mit `xz` in einem
`tar`-Archiv komprimiert, und es enthält alles: den Text
(`document.mdx`), `manifest.json` und `mimetype`, die sagen, was es ist, und
jedes Bild unter `media/`. Wer die Datei verschiebt, teilt oder sichert, hat
die Bilder darin.

- **Neu**: Neues Dokument, Neue Präsentation und Neue Vorlage in LosOS Cloud
  legen eine gepackte Datei an, `Unbenanntes Dokument.paperx` und so weiter. Die
  Box packt den Anfangstext, und jedes später eingefügte Bild kommt in die Datei.
- **Importieren** einer PowerPoint-, Word- oder OpenDocument-Datei aus LosOS
  Cloud erzeugt eine gepackte Datei. Daneben wird nichts geschrieben, zwei
  Importe mit je einem `image1.png` überschreiben einander also keine Bilder.
- **Öffnen** geht wie bei einer einfachen Datei: derselbe Editor, dieselbe
  Präsentation und derselbe PDF-Knopf, und wer zusammen bearbeitet, schreibt
  gemeinsam.
- **Umwandeln**: Im Seitenmenü eines einfachen Dokuments legt **Gepackte
  Kopie speichern** daneben eine gepackte Datei an und kopiert die Bilder aus
  demselben Ordner hinein. Das Original bleibt unverändert. Auf der Box tut
  `losos-office --pack Trip.paper` dasselbe, und `losos-office --unpack
  Trip.paperx` macht aus einer gepackten Datei wieder eine einfache mit ihren
  Bildern daneben. Keines von beiden überschreibt eine Datei.
- **Sicherheit**: Eine gepackte Datei wird nur geöffnet, wenn sie nichts
  außer diesen Bestandteilen als einfache Dateien mit sicheren Namen enthält
  und die Grenzen einhält (64 MiB gepackt, 160 MiB entpackt, 32 MiB je Bild).
  Alles andere wird ganz abgelehnt.

Diagramme werden genauso gepackt, als `.canvasx`: siehe [Diagrams](../in-depth/diagrams#files).

Die einfachen Formate funktionieren weiter; nichts wird umgewandelt, solange
Sie es nicht verlangen.

## Was privat bleibt \{#what-stays-private}

Der Editor läuft auf der Box und liest das Dokument direkt von ihrer
Platte. Nichts geht an jemand anderen: keine Update-Prüfungen, keine
Rechtschreib- oder Übersetzungsdienste, keine Schriften aus dem Internet.

Das Öffnen eines Dokuments läuft über LosOS Login, also kommen nur Leute in
das Dokument, die es selbst öffnen dürfen.

## Ein Ordner mit Dokumenten \{#a-folder-of-documents}

`losos.office.folder` nennt einen Ordner auf der Box, dessen Dokumente
LosOS Office selbst bearbeitet, statt der Dokumente in LosOS Cloud. In der Seitenleiste
erscheint dann nach **Store** der Eintrag **Dokumente**, für alle, die sich
anmelden. Er listet die Dokumente im Ordner und in den Ordnern darin auf
und öffnet jedes im Editor. Wie die übrigen Verwaltungsseiten antwortet er
nur im eigenen Netz der Box. Das ist für eine Box gedacht, die einen Ordner mit Dokumenten für
die Leute in ihrem Netz hält. Sonst lass ihn leer.
