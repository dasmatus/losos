---
title: Hivemind
sidebar_position: 10
mdx:
  format: md
---

# Hivemind

Hivemind ist der Weg, auf dem eine Box die Personen einer anderen,
ausgelasteten Box bedienen wird, und auf dem gemeinsamer Speicher zwischen
Boxen repliziert wird. Sein Kern, das Format und die Regeln der
Synchronisation, liegt in `backend/hivemind`. Die Verbindung zwischen
Boxen, das Umschalten am Edge und replizierte Volumes bauen in späteren
Versionen darauf auf.

## Objekte

Die Dateien einer Person liegen als Objekte dreier Arten vor:

- ein **Chunk**: 1 bis 16 KiB einer Datei, geschnitten, wo ein rollender
  Hash des Inhalts es bestimmt, sodass eine Änderung mitten in einer Datei
  ein oder zwei Chunks ändert und nicht den Rest;
- eine **Datei**: ihre Größe und die Liste ihrer Chunks;
- ein **Ordner**: seine Einträge, jeder mit Namen, Versionsvektor und der
  Box, die ihn schrieb. Ein gelöschter Eintrag bleibt als Grabstein.

Die ID eines Objekts ist BLAKE3 mit einem Schlüssel der Person über den
Klartext des Objekts. Eine Box, die die Objekte hält, aber nicht den
Schlüssel, sieht IDs, die ihr nichts verraten, und kann nicht prüfen, ob
eine bekannte Datei darunter ist.

## Versiegeln

Jedes Objekt wird mit AES-256-GCM versiegelt, unter einem Schlüssel aus
dem Schlüssel der Person und der ID des Objekts. Jeder Inhalt hat seinen
eigenen Schlüssel, daher ergibt dasselbe Objekt immer dieselben Bytes, und
es zweimal zu senden schadet nicht. Eine Box, die ein Objekt empfängt,
öffnet es und prüft, dass es den erbetenen Hash ergibt; ein verändertes
oder vertauschtes Objekt wird abgelehnt.

## Synchronisation

Eine Box sendet nur ihren **Kopf**: die ID des Wurzelordners der Person
und den Versionsvektor, unter 100 Bytes. Gleiche Köpfe beenden den
Austausch.

- **Träges Laden.** Eine Box, die einen Besucher bedient, fragt nach den
  Ordnern auf dem Pfad, den der Besucher öffnet, und bei einer Datei nach
  ihren Chunks. Sonst wird nichts übertragen.
- **Senden.** Die Box, die alles hat, listet, was der anderen fehlt. Eine
  Box mit ganzen Teilbäumen wird zu jedem Ordner einmal gefragt und nie
  hineingegangen; eine träge Box wird zu jeder ID gefragt.

Eine Änderung von zehn Bytes mitten in einer 200-KB-Datei überträgt vier
Objekte, etwa 10 KB: die neue Wurzel, den Ordner, die Chunk-Liste der
Datei und einen Chunk.

## Zusammenführen

Gleichzeitig auf zwei Boxen gemachte Schreibvorgänge werden ohne Verlust
zusammengeführt:

- ein späterer Schreibvorgang gewinnt;
- eine Änderung gewinnt gegen ein gleichzeitiges Löschen;
- ein Löschen nach einer Änderung bleibt gelöscht;
- zwei gleichzeitige Änderungen einer Datei bleiben beide erhalten, die
  andere als `name (from box).ext`, oder `name (from box) 2.ext`, wenn
  der Name schon vergeben ist;
- zwei gleichzeitig geänderte Ordner werden Eintrag für Eintrag
  zusammengeführt.

Das Ergebnis ist gleich, welche Box auch zusammenführt und in welcher
Reihenfolge die Versionen aufeinandertreffen.
