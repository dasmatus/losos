---
title: LosOS Sheets
sidebar_position: 4.7
slug: /manual/sheets
---

# LosOS Sheets

LosOS Sheets ist eine Tabelle, die zugleich eine Datenbank ist. Wählen Sie in
LosOS Cloud unter `https://<Adresse>/cloud/files` im Menü **Neu** die
Option **Neues Arbeitsbuch**; es öffnet sich unter `/sheets` mit dem neuen
Arbeitsbuch ausgewählt. Die Suche der Box findet LosOS Sheets und Ihre
Arbeitsbücher nach Namen. Eine Änderung im Raster ist ein
Datenbankschreibvorgang, und andere sehen sie, wenn sie das Raster das
nächste Mal laden.

![LosOS Sheets mit geöffnetem Arbeitsbuch "Household budget" auf seinem Blatt "Costs"; die Registerkarten Datei, Start, Bearbeiten, Einfügen, Format, Daten, Ansicht und Hilfe stehen über einem Raster mit den Spalten Item (text), Qty (number), Price (number) und Subtotal (formula), sechs Kostenzeilen und einer Total-Zeile. Die Subtotal-Zelle der ersten Zeile ist ausgewählt und die Formelleiste zeigt =Qty*Price.](@site/docs/img/sheets-grid-de.png)

## Arbeitsmappen, Blätter und Felder

Eine Arbeitsmappe ist eine Datenbankdatei im SQLite-Format unter
`/var/lib/losos-sheets`. Jedes Blatt darin ist eine echte SQL-Tabelle: die
Spalten sind typisierte Felder, die Zeilen Datensätze. Ein Feld kann `text`,
`number`, `boolean`, `date`, `formula` oder `mdx` sein. Die Namen, die Sie
Feldern geben, sind nur Daten; die SQL-Spalten haben erzeugte Namen, damit
aus einem Namen keine Anweisung werden kann.

Das Gerät liest und schreibt Arbeitsmappen mit der Engine von Turso. Sie
läuft in LosOS Sheets selbst und sendet nichts an Turso. Eine Arbeitsmappe,
die eine ältere Version mit SQLite angelegt hat, wird übernommen, sobald
LosOS Sheets sie zum ersten Mal liest. Die alte Datei bleibt als
`<workbook-id>.db.before-turso` daneben liegen.

Mit **New workbook**, **Add sheet** und **Add column** erstellen Sie eine
Mappe. Eine Zelle wird gespeichert, wenn Sie ihr Eingabefeld verlassen.

## Formeln

Eine Formel beginnt mit `=`, zum Beispiel `=Qty*2`,
`=SUM(Qty2:Qty9)` oder `=IF(Qty>10;"viele";"wenige")`. Dieselbe
kleine Grammatik wird im Gerät und im Browser verwendet: der Browser
berechnet die Formel in WebAssembly, damit das Raster beim Tippen einen Wert
zeigt, und der Dienst prüft vor dem Speichern, dass sie sich in einen
einzelnen SQL-Ausdruck übersetzen lässt. Es gibt nur `SUM`, `AVG`, `MIN`,
`MAX`, `COUNT`, `ABS`, `ROUND`, `POWER`, `LEN`, `UPPER`, `LOWER`,
`COALESCE` und `IF`, dazu Arithmetik, Vergleiche und `&` zum Verketten von
Text. Eine nicht ausdrückbare Formel wird abgelehnt; sie wird nie als SQL
oder JavaScript ausgeführt.

Klicken Sie auf eine Zelle mit einer Formel, um die Formel statt des
Ergebnisses zu sehen. Beim Tippen schlägt die Seite Spalten und Funktionen vor
und markiert, was falsch ist
([Hilfe beim Schreiben von Code](../reference/code-editors.md)). Enter
speichert und geht nach unten, Escape behält die alte Formel. Eine Formel liest
nur, was in eine Zelle getippt wurde, und kann die Ergebnisse einer Spalte mit
Formeln deshalb nicht verwenden.

## MDX-Zellen

Eine `mdx`-Zelle enthält MDX-Quelltext. Die Seite rendert ihn mit
demselben `losos-mdx`-Paket, das das Gerät verwendet und das nach
WebAssembly kompiliert wurde: eine feste Komponentenmenge, keine Ausdrücke
oder Importe und eine Erlaubnisliste für Tags, Attribute und URL-Schemas.
`<script>`, Ereignisattribute und `javascript:` erreichen die Seite nicht.
Mit **Edit MDX** ändern Sie den Quelltext.

## Tabellen importieren

Auf der Seite nimmt **Import Excel** eine `.xlsx`-, `.xlsm`- oder
`.xls`-Datei an. Blattnamen, Überschriften, typisierte Spalten, Werte und
Formeln werden übernommen; eine Formel, die die Grammatik nicht ausdrücken
kann, bleibt als Text und erscheint unter **Import notes**. Eine `.xls`-
Formel wird als zwischengespeicherter Wert importiert, weil dieses Format
Formel-Tokens statt Quelltext speichert; speichern Sie als `.xlsx`, um sie
zu übersetzen. Eine Datei mit mehr als 2.000.000 Zellen oder mehr als
256 MB nach dem Entpacken wird abgelehnt.

Denselben Import gibt es als Befehl auf dem Gerät:

```sh
losos-sheets import-excel budget.xlsx --root /var/lib/losos-sheets --name Budget
```

Er gibt die ID der neuen Arbeitsmappe und die Hinweise aus. Der Dienst
bietet dieselbe Umwandlung unter `POST /sheets/api/import/excel` an.

## Export nach Excel und OpenDocument

**Excel exportieren (.xlsx)** und **OpenDocument exportieren (.ods)** in
der Multifunktionsleiste laden die ganze Arbeitsmappe herunter, ein Blatt
pro Registerkarte, mit Feldnamen in der ersten Zeile. Formeln werden als
berechnete Werte exportiert; MDX-Zellen als ihr Quelltext. Diagramme,
Zellverbindungen und Formatierungen werden nicht exportiert.

Im CSV-Export beginnt Text, den ein anderes Programm als Formel ausführen
könnte, etwa `=1+1`, mit einem Apostroph. Zahlen bleiben, wie sie sind.

Auf dem Gerät:

```sh
losos-sheets export-xlsx <workbook-id> --root /var/lib/losos-sheets --out budget.xlsx
losos-sheets export-ods <workbook-id> --root /var/lib/losos-sheets --out budget.ods
```

Der Dienst bietet dieselben Downloads unter
`GET /sheets/api/workbooks/<id>/export.xlsx` und
`GET /sheets/api/workbooks/<id>/export.ods` an.

## Das native `.sheets`-Format

**Export .sheets** lädt eine Arbeitsmappe als `<id>.sheets` herunter,
**Import .sheets** liest sie zurück. Eine `.sheets`-Datei ist ein `tar.xz`-
Archiv mit drei Einträgen:

| Eintrag | Inhalt |
| ------- | ------ |
| `manifest.json` | Formatversion, Name und Blatt-IDs |
| `workbook.db` | die Datenbank, die auch SQLite öffnen kann |
| `document.mdx` | alle MDX-Zellen mit Blatt, Spalte und Zeile |

Auf dem Gerät:

```sh
losos-sheets export <Arbeitsmappen-ID> --root /var/lib/losos-sheets --out budget.sheets
losos-sheets import-sheets budget.sheets --root /var/lib/losos-sheets
```

Der Import nimmt bewusst nur Archive in dieser Form an. Ein Archiv wird
abgelehnt, wenn ein Eintrag nicht einen der drei Namen hat, absolut ist oder
`..` enthält, kein regulärer Eintrag ist oder die Größen- und Anzahlgrenzen
überschreitet. Die Datenbank wird vor dem Schreiben auf einen SQLite-Header
geprüft, und jede MDX-Zelle durchläuft zuerst den Sanitizer. Nichts aus der
Datei wird ausgeführt. Eine beschädigte Datenbank oder eine, die ein
anderes Programm mit `auto_vacuum` erstellt hat, wird abgelehnt, und es
entsteht keine Arbeitsmappe daraus.

So prüfen Sie eine MDX-Zelle im Terminal:

```sh
losos-sheets render-mdx cell.mdx
```

Das Modul ist standardmäßig aktiv (`losos.sheets.enable`). Es läuft als
unprivilegierter Benutzer `losos-sheets` auf einem Unix-Socket, den nur die
nginx-Gruppe öffnen kann, hinter LosOS Login. Der Zustand liegt unter
`/var/lib/losos-sheets` auf dem verschlüsselten dauerhaften Datenträger.
