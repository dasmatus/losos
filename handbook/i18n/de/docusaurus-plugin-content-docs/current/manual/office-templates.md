---
title: Dokumentvorlagen
sidebar_position: 4.65
slug: /manual/office-templates
---

# Dokumentvorlagen

Der Store unter **Apps › Vorlagen** bietet Vorlagen für LosOS Office für
Briefe und wissenschaftliche Arbeiten, jede nach einer nationalen Norm
oder dem Leitfaden, den man im jeweiligen Land einhalten soll. **Installieren**
legt eine Kopie (`.tmplt`) unter **Templates/&lt;Land&gt;** in deiner LosOS
Cloud ab, wo LosOS Office sie öffnet. Installierst du erneut, bleibt deine
Kopie erhalten, deine Änderungen an einer Vorlage werden also nie
überschrieben. Die Vorlagen kommen mit der Box; Liste und Installation
erreichen nichts außerhalb.

## Briefe und Anträge

| Vorlage | Land | Gestaltung |
|---|---|---|
| Business letter, DIN 5008 Form B | Deutschland | A4; Briefkopf 45 mm; Anschriftfeld 85 × 45 mm, 20 mm von links und 45 mm von oben, mit 17,7 mm Zusatz- und Vermerkzone; Informationsblock ab 125 mm; Ränder 25 mm links und 20 mm rechts; Falzmarken bei 105 und 210 mm, Lochmarke bei 148,5 mm; Betreff fett ohne das Wort „Betreff“; Datum 2026-12-14. |
| Business letter, DIN 5008 Form A | Deutschland | Wie Form B mit 27 mm Briefkopf: alles darunter 18 mm höher, Falzmarken bei 87 und 192 mm. |
| Letter, ÖNORM A 1080 | Österreich | Briefkopf 25 mm; linker Rand 24 mm; Ort und Datum rechtsbündig mit ausgeschriebenem Monat; Betreff ohne Bezeichnung zwei Zeilen darunter; Absatzabstand etwa die halbe Schriftgröße; Seitenzahlen als „- 2 -“. |
| Úradný list, STN 01 6910 | Slowakei | Ränder 25 mm links, mindestens 15 mm rechts, mindestens 25 mm oben; aufrechte Schrift 12 pt, einfacher Zeilenabstand, Blocksatz; Bezugszeichenzeile mit Tabstopps bei 5, 9 und 13,5 cm; Datum 14. 12. 2026; Betreff fett; Unterschrift in der rechten Hälfte; Anlagen und Verteiler darunter. |
| Žiadosť občana, STN 01 6910 | Slowakei | Brief einer Person an ein Amt: Absender oben, Anschrift des Amts, Ort und Datum, Betreff, Unterschrift. |
| Obchodní dopis, ČSN 01 6910 | Tschechien | Linker und rechter Rand 25 mm; einfacher Zeilenabstand, Blocksatz; Bezugszeichenzeile; Betreff fett ohne Punkt; Anrede mit Komma. |
| Business letter, block format | USA | US Letter; Ränder ein Zoll; jede Zeile linksbündig; einfacher Abstand mit Leerzeile zwischen Absätzen; Platz zum Unterschreiben. |
| Memo | USA | US Letter; Zeilen To, From, Date und Subject; ohne Anrede und Gruß. |
| Business letter, UK | Vereinigtes Königreich | A4; durchgehend linksbündig; offene Zeichensetzung; langes Datum (14 December 2026); „Yours sincerely“ oder „Yours faithfully“. |

## Wissenschaftliche Arbeiten

| Vorlage | Land | Gestaltung |
|---|---|---|
| Záverečná práca, STN ISO 7144 | Slowakei | A4; 35 mm links (25 mm und 10 mm für die Bindung), sonst 25 mm; 12 pt, Zeilenabstand 1,5, Blocksatz; Titelblatt gezählt, aber ohne Nummer; Kapitel 1, 1.1, 1.1.1, jedes Kapitel der ersten Ebene auf neuer Seite; Literatur nach STN ISO 690. |
| Závěrečná práce, ČSN ISO 7144 | Tschechien | A4; Bundsteg 35 mm, außen 15 mm, oben 25 mm, unten 20 mm; 12 pt, Zeilenabstand 1,5; Literatur nach ČSN ISO 690. |
| Student paper, APA 7 | USA | US Letter; Ränder ein Zoll; doppelter Zeilenabstand; Times New Roman 12 pt; Seitenzahl oben rechts auf jeder Seite; fettes, zentriertes Titelblatt; Einzug ein halber Zoll; References. |
| Paper, MLA 9 | USA | US Letter; Ränder ein Zoll; doppelter Zeilenabstand; Nachname und Seitenzahl oben rechts; Kopfblock auf der ersten Seite statt Titelblatt; Works Cited. |

Eine Hochschule oder ein Amt kann zu einer Norm eigene Regeln haben; wo sie
abweichen, gelten deren Regeln. Die Werte in den Tabellen stehen im
Vorspann jeder Vorlage (`page:`, `headings:` und bei Briefen `letter:`),
eine Kopie lässt sich also anpassen.

## Briefblöcke

Eine Briefvorlage setzt Anschriftfeld, Informationsblock und Absenderzeile
mit `<LetterPart part="…">`-Blöcken. Wo jeder sitzt, sagt der Schlüssel
`letter:` der Vorlage, gemessen vom Blattrand, damit die Anschrift beim
Druck in 100 % im Fenster eines DL- oder C6/5-Umschlags liegt. Falz- und
Lochmarken werden auf der Seite gezeichnet und am linken Rand gedruckt.

## Quellen

Die Normen selbst verkaufen die nationalen Stellen (DIN, Austrian
Standards, ÚNMS SR, ÚNMZ/ČAS). Die Maße oben folgen diesen öffentlichen
Zusammenfassungen:

- DIN 5008 und DIN 676: Haufe Akademie, *DIN 5008*; Forum Wirtschaftsdeutsch,
  *Die Anschrift gemäß DIN 676*; bayerische AGO, Anlage 2 (Form A und B).
- ÖNORM A 1080: OMC, *Layoutgestaltung nach ÖNORM A 1080*.
- STN 01 6910: *STN 01 6910 Pravidlá písania a úpravy písomností*
  (Zusammenfassung der Änderungen); *Normalizovaná úprava písomností*,
  Lehrtext zur Revision von 2023.
- ČSN 01 6910: Ústav pro jazyk český AV ČR, *Otázky a odpovědi k ČSN 01 6910
  (2014)*; *Formální úprava dopisu dle normy*, Lehrtext.
- US-Briefe und Memos: Purdue OWL, *Basic Business Letters*.
- Britische Briefe: UsingEnglish, *Business letter format*; Universität
  Twente, *English style guide: closing lines*.
- APA 7: APA Style, *Student paper setup*. MLA 9: MLA Handbook, 9. Auflage,
  nach Zusammenfassungen von Schreibzentren an Hochschulen.
- Abschlussarbeiten: STN ISO 7144 und ČSN ISO 7144; Richtlinie 9/2014 der
  Masaryk-Universität; Leitfäden slowakischer Hochschulen (Žilina, Prešov).
