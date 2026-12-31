---
title: Im Detail
sidebar_position: 0
sidebar_label: Überblick
slug: /in-depth
mdx:
  format: md
---

# Im Detail

![Die Übersicht für Juraj mit den letzten Dateien des Teams.](@site/docs/img/overview-de.png)

Der Rest dieses Handbuchs richtet sich an die Besitzer einer Box. Dieses
Kapitel ist für die Leute, die LosOS bauen, eine Edge betreiben oder ein
Release erstellen: wie die Teile zusammenarbeiten, warum jedes dort ist, wo es
ist, und wie man sie ändert.

LosOS ist eine NixOS-Appliance für einen Mini-PC. Sie betreibt LosOS Cloud für
deine eigenen Dateien und kann freien Speicherplatz und CPU-Leistung an ein
Mesh anderer LosOS-Boxen verleihen. Es gibt kein SSH und keine Login-Shell.
Du verwaltest die Box über eine Webseite, und sie aktualisiert sich selbst.

Das Root-Dateisystem ist ein tmpfs, das bei jedem Start neu aufgebaut wird.
Nur die in `modules/impermanence.nix` aufgeführten Verzeichnisse bleiben
erhalten, und zwar auf einer verschlüsselten Partition `/persist`.

## Seiten {#pages}

- [Installation im Detail](/in-depth/install.md). Das Installer-ISO, Secure Boot, TPM, das
  Demo-Image, das Vergrößern der Festplatte.
- [Administration](/in-depth/administration.md). Die Admin-UI, Einstellungen, Updates
  und der nächtliche Neustart.
- [Mesh](/in-depth/mesh.md). Speicher und Rechenleistung für andere Boxen bereitstellen.
- [Marktplatz](/in-depth/market.md). Den Speicher und die CPU verkaufen, die eine
  Box schon teilt.
- [Virtuelle Maschinen](/in-depth/virtual-machines.md). Maschinen im Mesh mieten
  und Maschinen anderer Boxen hosten.
- [KI-Modelle](/in-depth/ai-models.md). Arbeitsspeicher an Modelle verleihen,
  die auf mehrere Boxen verteilt sind, und ihre Antworten pro Token bezahlen.
- [App-Format](/in-depth/app-format.md). Eine Compose-Datei pro App, als
  Stack auf dem Docker von notshared ausgeführt: was die Box damit macht und wie
  man eine installiert.
- [Docker pro Konto](/in-depth/docker.md). Ein Docker ohne root für jedes
  Konto, ausgeführt von einem eigenen Benutzer, den nur lososd erreicht, und
  Swarm zwischen Boxen.
- [Docker-Volumes auf mehreren Boxen](/in-depth/docker-volumes.md). Die Daten
  eines Dienstes in Kopien auf gekoppelten Boxen, auch wenn eine Box aus ist.
- [Mit KI bauen](/in-depth/widget-builder.md). Ein Sprachmodell auf der Box
  schreibt ein Widget oder eine App nach einer Beschreibung, und die Box
  prüft und probiert es aus.
- [Edge-Gateway](/in-depth/master-proxy.md). Die Box aus dem Internet erreichen, ohne
  einen Port zu öffnen.
- [Edge-Föderation](/in-depth/edge-federation.md). Deine eigene Edge im LAN, weitergeleitet über die offiziellen.
- [Webseite der Edge](/in-depth/edge-web-ui.md). Die Seite unter `/manage/`, von der eine Firmen-Edge ihre Boxen verwaltet.
- [Eine Anmeldeadresse für alle Boxen](/in-depth/edge-sign-in.md). Die Seite `/sign-in` auf der Edge, die dich zu der Box mit deinem Konto weiterleitet.
- [Diagramme](/in-depth/diagrams.md). Der Diagrammeditor unter `/diagrams/`:
  eine endlose Fläche aus Karten und Pfeilen in JSON-Canvas-Dateien,
  gemeinsam bearbeitet, mit LosOS Cloud und Maschinenkarten.
- [Härtung](/in-depth/hardening.md). Die standardmäßige Härtungsbasis und die
  optionalen Schalter.
- [Startbewertung](/in-depth/boot-assessment.md). GRUB zählt die Versuche einer
  neuen Generation und kehrt von selbst zur letzten guten zurück.
- [Der Binär-Cache](/in-depth/binary-cache.md). Wo die gebauten Pakete liegen und
  was der LosOS-Cache wo speichert.
- [TPM und der Festplattenschlüssel](/reference/tpm.md). Was der Chip leistet
  und was einer Box ohne ihn fehlt.
- [Sicherheitsmodell](/reference/security-model.md). Wogegen geschützt wird und wogegen
  nicht.
- [Architektur](/in-depth/architecture.md). Wie die Teile zusammenarbeiten.

## Im Vergleich mit Alternativen {#compared-with-alternatives}

- **Ein NAS (Synology, QNAP).** Dieselbe Idee, eine Box mit Web-UI. Der
  Unterschied: Das Root-Dateisystem wird hier bei jedem Start verworfen,
  sodass die Änderungen eines Angreifers nur bis zum nächsten Neustart
  bestehen, und der kommt spätestens jede Nacht um 00:07. Außerdem kannst du
  alles, was auf der Box läuft, lesen und selbst neu bauen.
- **Ein VPS.** Die Box steht bei dir zu Hause, und ihre Festplatte ist
  verschlüsselt. Der Schlüssel ist im TPM-Chip der Box versiegelt oder liegt
  auf einem Rechner ohne Chip auf der Boot-Partition. Der optionale
  [Edge-Gateway](/in-depth/master-proxy.md) gibt ihr eine öffentliche Adresse ohne
  eingehenden Port.
- **Reines NixOS.** Du könntest das alles selbst schreiben. Hier ist es
  bereits geschrieben, und Benutzertrennung, verschlüsselte Persistenz,
  Vergrößern der Festplatte, Härtung und die Bedingungen für das Mesh haben
  jeweils einen VM-Test.
- **Andere Self-Hosting-Lösungen.** Keine davon verleiht Kapazität an ein
  Mesh nur dann, wenn das Zeitfenster des Besitzers offen ist *und* die Box
  untätig ist.

## Was es nicht ist {#what-it-is-not}

- Kein Allzweck-Server. Eine Shell gibt es bewusst nicht.
- Kein Backup. Bewahre Kopien von `/persist` an anderer Stelle auf.
- Nicht fertig.
