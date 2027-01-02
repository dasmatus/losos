---
title: Der Binär-Cache
sidebar_position: 8.7
mdx:
  format: md
---

# Der Binär-Cache

Nix kann jedes LosOS-Paket aus dem Quellcode bauen, aber auf einem Mini-PC
dauert das Stunden. Deshalb baut die CI jedes Paket einmal, signiert und
veröffentlicht es, und Nix lädt das Ergebnis herunter. Diese Seite erklärt, wo
diese Dateien liegen, was der LosOS-Cache unter `proxy.losos.dasmat.us` tut und
was er wo speichert.

![GHCR schickt Paketangaben an den LosOS-Cache auf Render und Dateien direkt an Nix. Der Cache tauscht in beide Richtungen Daten aus mit Nix, stündlich mit einer Summen-Datenbank auf Neon, mit einer Pfad-Datenbank auf Neon, mit einem Objektspeicher auf Neon und mit einem KV-Cache auf Render. Der KV-Cache wird jede Minute in den Objektspeicher kopiert und kann von dort wieder gefüllt werden.](/img/diagrams/binary-cache-de.svg)

Ein Pfeil mit zwei Spitzen bedeutet, dass Daten geschrieben und wieder gelesen
werden. Der gestrichelte Pfeil ist ein Download, der nicht durch den Cache geht.

## Wo die Dateien liegen {#where-the-files-are}

Die Pakete liegen in der Container-Registry von GitHub, GHCR, unter
`ghcr.io/dasmatus/losos/nix-cache`. Jeder Pfad im Nix-Store ist dort ein
Artefakt, benannt nach seinem Hash, mit zwei Teilen: einer kurzen Beschreibung,
der narinfo, und dem komprimierten Paket, dem NAR. Die CI signiert jeden Pfad
vor der Veröffentlichung. Nix prüft die Signatur mit einem Schlüssel, den es
schon hat. Ändert ein Server unterwegs ein Paket, lehnt Nix es ab.

Manche Programme braucht die Box erst, wenn du eine Einstellung einschaltest,
zum Beispiel die Speicherprogramme für das Mesh. Auch die veröffentlicht die CI:
Sie baut LosOS mit allen Schaltern eingeschaltet und fragt dann den Cache nach
jedem Programm. Eine Version, der ein Programm fehlt, kommt weder in den
wöchentlichen noch in einen anderen Kanal. Ein Schalter löst also nur einen
Download aus.

## Was passiert, wenn Nix fragt {#what-happens-when-nix-asks}

1. Nix fragt zuerst `cache.nixos.org`. Den LosOS-Cache fragt es nur nach dem,
   was dort fehlt.
2. Der LosOS-Cache sucht den Pfad in seinem Arbeitsspeicher. Ist er nicht
   dort, fragt er GHCR. Auf einen Pfad, den GHCR nicht hat, antwortet er mit
   404, und Nix baut ihn.
3. Der Cache schickt Nix die narinfo und holt währenddessen bei GHCR einen Link
   zur Datei. Der Link ist signiert und einige Minuten gültig.
4. Nix fragt nach der Datei, und der Cache antwortet mit diesem Link. Nix lädt
   direkt aus dem Speicher von GHCR herunter. Ist noch kein Link bereit und
   liegt die Datei im Objektspeicher, schickt der Cache Nix dorthin.

Wenn GHCR nicht antwortet, antwortet der Cache mit 503, und Nix versucht es
später noch einmal.

## Was wo gespeichert ist {#what-is-stored-where}

Der Cache läuft auf Render und schreibt nichts auf die eigene Platte. Was einen
Neustart überstehen muss, liegt an vier anderen Orten:

| Ort | Was dort liegt | Wann geschrieben wird |
| --- | --- | --- |
| KV-Cache auf Render | Die Summen, das Diagramm der letzten Stunde, wie oft jede Datei heruntergeladen wurde und wie viel der Objektspeicher diesen Monat gesendet hat | Jede Minute |
| Objektspeicher auf Neon | Kopien der kleinen Dateien, die am häufigsten verlangt werden, und eine Kopie dessen, was der Cache im KV-Cache hat | Dateien alle zehn Minuten, die Kopie jede Minute |
| Pfad-Datenbank auf Neon | Die Pfade, die jede Version installiert, und die Pfade, nach denen der Cache GHCR fragen musste | Bei einer neuen Version und höchstens einmal pro Minute |
| Summen-Datenbank auf Neon | Eine zweite Kopie der Summen | Jede Stunde |

**Der KV-Cache** hält seine Daten nur im Arbeitsspeicher. Verliert er sie,
während der Cache läuft, schreibt der Cache seine Summen zurück. Startet der
Cache und findet den KV-Cache leer, füllt er ihn aus der Kopie im
Objektspeicher.

**Der Objektspeicher** enthält Dateien bis 1 MB, die mehr als einmal verlangt
wurden. Der Cache sendet daraus höchstens 4.000 MB im Monat, weil der
kostenlose Tarif bei 5 GB endet. Danach kommen alle Dateien wieder von GHCR.

**Die Pfad-Datenbank** erspart die erste Frage an GHCR. Der Cache liest sie beim
Start und alle sechs Stunden und antwortet dazwischen aus dem Arbeitsspeicher.
Nix wartet nie auf diese Datenbank.

**Die Summen-Datenbank** wird nur gelesen, wenn der Cache startet und aus dem
KV-Cache keine Summen hat.

Der Cache funktioniert auch, wenn einer der vier Orte nicht erreichbar ist. Die
Suche dauert dann länger, oder die Summen sind älter.

## Auf einer Box {#on-a-box}

Eine Box benutzt den Cache auf Render nicht. Dasselbe Programm läuft auf ihr
selbst, auf `127.0.0.1:8787`, und liest GHCR direkt, ohne Datenbank und ohne
Objektspeicher. Davor, auf `127.0.0.1:8790`, behält die Box eine Kopie von
allem, was Nix herunterlädt, bis zu `losos.cache.local.maxSize` (8 GB). Das
nächtliche Aufräumen löscht Bauwerkzeuge, die der nächste Umbau wieder braucht,
und die kommen dann aus dieser Kopie statt aus dem Internet.

Der Cache auf Render ist für die CI und für Leute, die LosOS auf dem eigenen
Rechner bauen. [LosOS Desktop](https://github.com/losos-project/desktop) benutzt
dasselbe Programm als eigenen Dienst für seine eigenen Pakete.

## So prüfst du ihn {#checking-it}

- `https://proxy.losos.dasmat.us/stats` zeigt, wie viele Pfade gefunden wurden
  und wie viele fehlten.
- `https://proxy.losos.dasmat.us/nix-cache-info` antwortet mit einigen Zeilen
  Text, wenn der Cache läuft.

Das Programm heißt `losos-ghcr-cache` und liegt in
[losos-project/common](https://github.com/losos-project/common/tree/main/crates/ghcr-cache).
Seine README nennt alle Einstellungen. Der Teil auf der Box steht in
`modules/cache.nix`.
