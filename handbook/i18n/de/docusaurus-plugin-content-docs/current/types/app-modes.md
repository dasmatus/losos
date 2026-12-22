---
title: Wo die Apps laufen
sidebar_position: 5
---

# Wo die Apps laufen

LosOS Cloud und LosOS Repos sind Dienste der Box selbst, wie die Admin-Seiten.
Jeder läuft als eigener Systemdienst mit eigenem Datenverzeichnis, und
keiner braucht Docker Swarm oder das Mesh. Du findest sie auf jeder Box unter
denselben Adressen.

Apps, die du im Bereich Store installierst, laufen an einem von zwei Orten,
je nachdem, als wer sie laufen:

| Läuft als       | Wo sie läuft                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------ |
| **notshared**   | Rootless Docker als Konto `notshared` (Zusätze auf Podman), als du. Ein Mesh ist nicht nötig.    |
| **shared**      | Rootless Docker als Konto `shared`, das nur läuft, solange die Box ihre Festplatte mit einem Mesh teilt. |

## Lokale Apps, getrennt vom Mesh

Die geteilten Apps der Box laufen auf ihrem eigenen `shared`-Rootless-Docker-Daemon.
Das [Mesh](../in-depth/mesh.md) ist Docker Swarm, betrieben im LAN oder hinter
einer Edge, und eine eigene Schicht. LosOS legt die Apps der Box nie in das
Swarm-Mesh. Deine eigenen Apps müssen ohne das Mesh starten, und die Box
startet jede Nacht um 00:07 neu, ein Mesh-Ausfall über Mitternacht darf sie
also nie vom Netz nehmen.

![Das Innere einer Box: Rootless Docker pro Konto betreibt die als shared installierten Apps, während Docker Swarm das Mesh ist, mit Routing Mesh, verschlüsseltem losos-mesh-Overlay und gemeinsamem Hivemind-Speicher.](@site/docs/img/box-architecture-de.svg)

## Wo die Apps sind \{#where-the-apps-are}

![Der Store: deine Apps, die Apps auf der Box und die Seiten unter Store in der Seitenleiste.](@site/docs/img/apps-de.png)

| App          | Adresse             | Hinweis                                                                                   |
| ------------ | ------------------- | ----------------------------------------------------------------------------------------- |
| LosOS Cloud  | `/cloud/`           | Die Apps für Computer und Telefon bekommen die Adresse der Box ohne Pfad.                 |
| LosOS Repos    | `/repos/`             | Schalte es im Bereich Store ab, wenn du es nicht willst.                                   |
| Admin-Seiten | `/`                 | Nur im LAN.                                                                               |
| Handbuch     | `/handbook/`        | Nur im LAN.                                                                               |
