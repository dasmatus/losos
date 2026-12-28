---
title: Jobs
sidebar_position: 4.95
slug: /manual/jobs
---

# Jobs

Ein Job ist ein Container, der einmal läuft und danach entfernt wird: ein
Skript über ein paar Zahlen, ein Rendering, ein Test. **Einstellungen → Mesh →
Jobs** startet ihn auf einer Box deines eigenen
[Docker Swarm](../in-depth/docker#swarm) oder im Mesh mit Rechenstunden, die du
auf dem [Marktplatz](../in-depth/market) gekauft hast. Nur Administratoren
sehen ihn.

## Einen Job starten

Drücke **Job starten** und fülle das Formular aus.

- **Wo** zeigt die bereiten Boxen deines Swarm. Mit einem Edge, der Jobs
  ausführt, stehen dort auch das Mesh und deine eigene Box über den Edge.
- **Image** ist das Container-Image. Deine Box nimmt jedes. Das Mesh nimmt nur
  die, die der Betreiber des Edge aufgelistet hat, jedes mit seinem Digest.
- **Befehl** wird von der Shell des Images ausgeführt. Lass ihn leer für den
  eigenen Befehl des Images.
- **vCPUs**, **Speicher** und **Zeitlimit** sind das Höchste, was der Job
  nutzen darf. Das Zeitlimit reicht bis 24 Stunden, und ein Job, der es
  erreicht, wird gestoppt.

Die Liste zeigt den Zustand jedes Jobs und seinen Exit-Code, wenn er nicht
null ist. **Ausgabe** zeigt die letzten 64 KB, die er ausgegeben hat, auch
während er läuft. **Stoppen** beendet ihn und behält die Ausgabe.

## Was ein Job nicht kann

- Er hat kein Netzwerk, also muss das Image alles mitbringen, was er braucht.
- Seine Dateien sind schreibgeschützt, bis auf 256 MiB in `/tmp`, die mit ihm
  verschwinden.
- Er läuft als gewöhnlicher Benutzer ohne Rechte.
- Zurück bekommst du nur, was er ausgibt.

## Wo Jobs laufen

Dein eigener Swarm braucht keinen Edge. Starte den Job auf einer Box, die den
Swarm verwaltet; eine Box, die nur Worker ist, zeigt keine. Für deine eigenen
Jobs gelten die Stunden nicht, in denen du deine Box anderen leihst.

Ein Job im Mesh wartet, bis sich das Rechenfenster des Verkäufers öffnet.
Schließt es, während er läuft, wird er unterbrochen und nicht neu gestartet.
Ein Job, den einen Tag lang keine Box übernimmt, wird verworfen. Ist der Edge
weg, läuft ein begonnener Job weiter, bis er endet oder der Edge zurück ist.

## Was ein Job im Mesh kostet

Der Start nimmt den längsten möglichen Lauf aus deiner Rechenbestellung: vCPUs
mal Zeitlimit, aufgerundet auf ganze Stunden. Wenn er endet, gehen die nicht
genutzten Stunden zurück. Ein unterbrochener Job wird stattdessen abgerundet,
und einer, der nie gestartet ist, kostet nichts. Ein Job auf deiner eigenen Box
ist kostenlos.

## Für den Betreiber eines Edge

`losos.edgeGateway.jobs.enable` schaltet gemietete Jobs ein, auf einem Edge mit
Marktplatz und Mesh. `losos.edgeGateway.jobs.images` listet die Images, die ein
Job ausführen darf, und `losos.edgeGateway.jobs.memoryPerVcpu` begrenzt den
Speicher je vCPU, ohne Änderung auf 2048 MiB.

Eine Box nennt dem Swarm ihren Namen selbst. Eine veränderte Box könnte den
Namen einer anderen verwenden und deren Jobs bekommen, also ihre Befehle und
Ausgaben lesen. Miete für Arbeit, die du dem Verkäufer zeigen würdest.
