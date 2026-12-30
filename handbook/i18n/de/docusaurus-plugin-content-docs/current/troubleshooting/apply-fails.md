---
title: Anwenden schlägt fehl
sidebar_position: 9
slug: /troubleshooting/apply-fails
---

# Anwenden schlägt fehl

<div className="losos-symptom">

**Was du siehst:** Nach **Anwenden** sagt die Benachrichtigung „Das ließ
sich nicht starten“ oder „Die Änderungen konnten nicht angewendet werden“,
oder das Widget **Änderungen** auf der Übersicht führt den Job als
fehlgeschlagen. Die Box läuft mit ihren alten Einstellungen weiter.

</div>

![Die Übersicht nach einem fehlgeschlagenen Anwenden: Die Kachel Einstellungen zeigt einen roten Punkt und Eine Änderung ist fehlgeschlagen.](@site/docs/img/overview-apply-failed-de.png)

## Was ein fehlgeschlagenes Anwenden bedeutet \{#what-a-failed-apply-means}

Nichts hat sich geändert. Ein Rebuild wird entweder fertig, und die Box
wechselt darauf, oder er schlägt fehl, und das bisherige System läuft
weiter. Ein Rebuild ändert deine Dateien nie.

## Ursachen, die wahrscheinlichste zuerst \{#causes-most-likely-first}

1. **Eine Box von vor dem 7. Oktober 2026.** Jedes Anwenden auf einer
   installierten Box antwortete „Das ließ sich nicht starten“, weil der
   Rebuild-Befehl nicht im Pfad des Dienstes lag. Pull Request #71 hat das
   behoben, und das Update um 03:00 installiert die Korrektur. Das
   nächtliche Update benutzt einen anderen Pfad und hatte den Fehler nie. Bis
   die Korrektur installiert ist, kannst du in den Bereichen keine
   Einstellungen ändern.
2. **Eine Box, die schon einen Rebuild macht.** Die Benachrichtigung sagt
   das. Warte, bis der laufende Job fertig ist, was das Widget Änderungen
   zeigt, und wende dann noch einmal an.
3. **Die Festplatte ist voll.** Ein Rebuild braucht Platz. Siehe
   [Kein Platz mehr](out-of-room).
4. **Eine Einstellung, die die Box nicht übernehmen kann.** Ein Name mit
   einem Zeichen, das die Prüfungen nicht abgefangen haben, ein Port, der
   schon belegt ist. **Verwerfen**, eine Sache nach der anderen ändern,
   wieder anwenden und schauen, welche fehlschlägt.
5. **Die Upgrade-Quelle ist nicht erreichbar.** Wenn die Upgrade-Quelle der
   Box auf GitHub zeigt und das Internet ausgefallen ist, schlägt ein
   Rebuild fehl, der etwas herunterladen muss. Warte, oder wende an, sobald
   das Internet wieder da ist. Die eigene Beschreibung der Box braucht nie
   das Internet.
6. **Der Strom fiel beim Speichern aus.** Dann kann der Änderungsverlauf der
   Box beschädigt sein, und ein Anwenden scheiterte sofort mit "corrupted
   loose reference" oder "reference broken". Auch eine Datei ihrer
   Beschreibung kann leer zurückbleiben, und der Fehler lautete dann "syntax
   error, unexpected end of file". Die Box erkennt jetzt beides beim nächsten
   Anwenden, repariert es und macht weiter. Deine Einstellungen bleiben. Der
   Verlauf kann an diesem Tag neu beginnen.

## Was tun, wenn es immer wieder fehlschlägt \{#what-to-do-when-it-keeps-failing}

- Lies den Grund. Das Widget Änderungen zeigt den Fehler, mit dem der
  Rebuild geendet hat, und in [Einstellungen › Protokolle](../manual/logs)
  steht unter **Updates und Änderungen** alles, was er ausgegeben hat.
- Warte auf die nächsten 03:00 Uhr. Der nächtliche Rebuild führt denselben
  Job mit derselben Einstellungsdatei aus. Schlägt auch er fehl, lässt er
  die Box, wie sie ist.
- **Einstellungen → Zurücksetzen** setzt jede Einstellung zurück und baut
  aus den Standardwerten neu. Die Standardwerte sind die eine
  Beschreibung, die erwiesenermaßen auf jeder Box funktioniert. Deine
  Dateien bleiben.
- [Hol dir Hilfe](getting-help) mit dem Text, den das Widget Änderungen für
  den fehlgeschlagenen Job zeigt.
