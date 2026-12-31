---
title: Hivemind
sidebar_position: 10
mdx:
  format: md
---

# Hivemind

Hivemind ist der Weg, auf dem eine Box die Personen einer anderen,
ausgelasteten Box bedient, und auf dem gemeinsamer Speicher zwischen Boxen
repliziert wird. Sein Kern, das Format und die Regeln der Synchronisation,
liegt in `backend/hivemind`; der Dienst, der die Hives auf einer Box hält
und sich mit gekoppelten Boxen verbindet, `losos-hivemind`, liegt in
`backend/hivemind-server`. Das Umschalten am Edge verwendet ihn (unten);
ebenso die
[Docker-Volumes mit Kopien auf mehreren Boxen](docker-volumes.md).

## Objekte

Die Dateien einer Person liegen als Objekte dreier Arten vor:

- ein **Chunk**: 1 bis 16 KiB einer Datei, geschnitten, wo ein rollender
  Hash des Inhalts es bestimmt, sodass eine Änderung mitten in einer Datei
  ein oder zwei Chunks ändert und nicht den Rest;
- eine **Datei**: ihre Größe und die Liste ihrer Chunks;
- ein **Ordner**: seine Einträge, jeder mit Namen, Versionsvektor und der
  Box, die ihn schrieb. Ein gelöschter Eintrag bleibt, als gelöscht markiert
  (Tombstone).

Die ID eines Objekts ist BLAKE3 mit einem Schlüssel der Person über den
Klartext des Objekts. Eine Box, die die Objekte hält, aber nicht den
Schlüssel, sieht nur IDs. Sie kann daraus den Inhalt nicht ableiten und nicht
prüfen, ob eine bekannte Datei darunter ist.

## Versiegeln

Jedes Objekt wird mit AES-256-GCM versiegelt, unter einem Schlüssel aus
dem Schlüssel der Person und der ID des Objekts. Jeder Inhalt hat seinen
eigenen Schlüssel, daher ergibt dasselbe Objekt immer dieselben Bytes, und es
zweimal zu senden ändert nichts. Eine Box, die ein Objekt empfängt,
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
  Box mit ganzen Teilbäumen wird zu jedem Ordner einmal gefragt. Hat sie den
  Ordner, wird sie zu dessen Inhalt nicht mehr gefragt. Eine träge Box wird zu
  jeder ID gefragt.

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
Reihenfolge die Versionen zusammengeführt werden.

## Koppeln

Zwei Boxen vertrauen einander erst, wenn ihr Besitzer sie koppelt. Eine Box
zeigt einen Code aus 20 Zeichen; der Besitzer tippt ihn auf der anderen
ein. Jede Seite beweist über ihren eigenen Namen, ihre Verbindungsadresse und
ihren öffentlichen Schlüssel, dass sie den Code kennt, sodass eine Box
dazwischen ohne den Code weder Schlüssel noch Adresse einer Seite ersetzen
kann. Eine Box schreibt unter einer Kennung, die aus ihrem Schlüssel
abgeleitet ist, nicht aus ihrem Namen, sodass zwei gleichnamige Boxen nie
die Änderungen der anderen überschreiben. Ein Code gilt einmal, richtig oder falsch,
und zehn Minuten lang. Der Kopplungspfad antwortet nur, solange ein Code
angezeigt wird.

## Die Verbindung

Gekoppelte Boxen verbinden sich über einen WebSocket am LAN-Port 2334. Die
Verbindung beginnt mit einem Handshake, in dem beide Boxen alle bisher
gesendeten Nachrichten mit ihren Schlüsseln signieren, ECDSA P-521 und
ML-DSA-87 zusammen, und die Box, die die Verbindung aufbaut, einen nur für
diese Verbindung gemachten Schlüssel schickt, P-521 und ML-KEM-1024 zusammen.
Jeder Rahmen nach dem Handshake wird mit AES-256-GCM unter Schlüsseln aus
diesem Austausch versiegelt, einem je Richtung, und nummeriert, sodass eine Box
dazwischen keinen Rahmen lesen, wiederholen, umordnen oder zurückspiegeln kann.
Eine nicht gekoppelte Box wird beim Handshake abgewiesen, außer einer [hinter
demselben Edge-Gateway](docker-volumes.md#same-gateway), die das Gateway mit
ihrem Schlüssel nennt. Sie erreicht verschlüsselte Kopien von Volumes und sonst
nichts hier.

Eine Box, deren Personen LosOS Chat benutzen, sagt den gekoppelten Boxen auch,
wer auf ihr ist: den Anmeldenamen jeder Person und den Namen, den sie gewählt
hat. Das wiederholt sie jede halbe Minute, und nichts davon wird auf einer
Festplatte gespeichert. LosOS Repos bietet diese Personen an, wenn jemand
[ein Repository teilt](../manual/losos-repos.md#choose-who-works-on-it).

## Kandidaten

Der Hive einer Person liegt auf ihrer Heimatbox, der ersten Box, zu der der
Edge sie geschickt hat. Solange die Heimatbox ausgelastet ist, sendet sie den
Kopf der Person an die gekoppelten Boxen, die der Edge vorschlägt,
und die Box, auf der sich die Person anmeldet, holt nur, was sie öffnet.
Die anderen Kandidaten löschen ihre Kopie sofort; der benutzte löscht sie
am Ende der Sitzung. Nur eine Box, die ihren Speicher teilt, nimmt Daten
anderer Personen an, und sie hält nur versiegelte Objekte, für die sie
keinen Schlüssel hat.

## Umschalten unter Last

Jeder Heartbeat sagt dem Edge, wie ausgelastet die Box ist, und von
hivemind ihren Schlüssel, ob sie ihren Speicher teilt und mit welchen Boxen
sie gekoppelt ist. Ist eine Box eine Minute lang stärker als 1,5 pro Kern
ausgelastet oder kommt ihr Heartbeat eine Minute zu spät, schickt der Edge
ihre Namen an eine gekoppelte Box, die ihren Speicher teilt und mit der sie
gegenseitig gekoppelt ist, und kehrt zurück, sobald die Heimbox fünf Minuten
lang nicht ausgelastet war. Der Edge reicht TLS weiterhin nur durch: Die
Heimbox hat vorher ihre eigenen Zertifikate über die gekoppelte Verbindung
geschickt, und die Ersatzbox antwortet damit unter den Namen der Heimbox.
Solange sie ausgelastet ist, nennt die Antwort auf den Heartbeat die
Kandidaten, und die Heimbox sendet ihnen die Köpfe ihrer Leute wie oben. Der
Edge hält keinen Schlüssel und liest nichts.

## Geteilte Ordner

Ein geteilter Ordner gehört keiner Person und hat keine Heimatbox: Jede
gekoppelte Box, die ihn hält, hat ihre eigene Kopie und schreibt hinein.
Eine Box sammelt den Ordner, indem sie jede gekoppelte Box nach ihrem Kopf
fragt, nur die Objekte holt, die ihr fehlen, und zusammenführt, sodass
Schreibvorgänge auf verschiedenen Boxen alle bleiben. Die Konfiguration
des Netzes ([Autoprovision](autoprovision.md)) ist einer davon: Jede Box
schreibt nur an ihre eigene Stelle darin, signiert, und die Box, die ihn
liest, entscheidet anhand der Signaturen, was sie übernimmt.

## In den Admin-Seiten

Hivemind läuft, solange die Box etwas teilt: mit diesem Netzwerk, mit dem Mesh
oder die Konfiguration des Mesh ([Autoprovision](autoprovision.md)). Eine Box, die
nichts teilt, behält ihre Kopien und gibt keine davon heraus.

**Mesh** hat einen Abschnitt **Schwarm**. Er listet die Boxen, mit denen
diese gekoppelt ist, und die Adresse, auf der die Verbindung jeder davon
antwortet, und er markiert die Box, auf die der Edge die Personen dieser
Box verlegt hat, solange sie ausgelastet ist. Er sagt auch, ob diese Box
für andere einspringt, was sie nur tut, solange sie ihren Speicher teilt.
Unter der Liste zeigt **Code anzeigen** den Kopplungscode dieser Box, und
das Formular daneben koppelt mit einer Box, die einen zeigt: Geben Sie
deren Namen ein, etwa `other-box.local`, und ihren Code. Nur
Administratoren sehen den Abschnitt. In einem Netzwerk ohne Edge-Gateway bilden
gekoppelte Boxen, die teilen, auch einen gemeinsamen
[Docker Swarm](docker.md#sharing-switch). Koppeln Sie deshalb nur Boxen, denen
Sie gegenseitig ihre Dienste anvertrauen.

![Der Bereich Hive auf der Mesh-Seite mit dem Status dieser Box, den gekoppelten Boxen attic.local und garage.local, der Schaltfläche zum Anzeigen eines Codes und dem Kopplungsformular.](@site/docs/img/mesh-hive-de.png)
