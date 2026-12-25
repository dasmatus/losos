---
title: Eine Firma mit eigenem Edge-Gateway
sidebar_position: 3
---

# Eine Firma mit eigenem Edge-Gateway

Eine Firma betreibt mehrere Boxen in einem Netz und einen eigenen
Edge-Server, entweder in diesem Netz oder auf einem gemieteten Server. Alles
bleibt in der Firma. Die Boxen finden die Edge im LAN, teilen Festplatte und
CPU untereinander und antworten über die Edge der Firma unter deren Domain.
In einem Netz ganz ohne Internet ist das der Weg, Speicher zu bündeln. Ein
ständig laufender Rechner im LAN betreibt die Edge, und die Boxen finden sie
von selbst.

## Was genauso ist wie bei der LosOS-Edge \{#what-is-the-same-as-the-losos-edge}

- Fernzugriff unter der Domain der Edge, ohne dass auf den Boxen Ports
  geöffnet werden.
- Das Mesh, mit einem gemeinsamen, replizierten Festplatten-Pool und freier
  Rechenleistung über die Boxen der Firma hinweg, eingeplant innerhalb der
  eigenen Stunden jeder Box.
- Erkennung im LAN. Eine Box im selben Netz findet die Edge innerhalb eines
  20-Sekunden-Suchlaufs, ohne dass ihr jemand die Adresse nennt, und der
  Bereich Mesh zeigt sie als **In diesem Netzwerk**.
- Die Admin-Seiten jeder Box bleiben nur im LAN erreichbar.

![Der Bereich Mesh in einem Firmennetz: die Büro-Edge, gefunden In diesem Netzwerk, mit dem Warnzeichen, weil sie nicht offiziell ist.](@site/docs/img/mesh-company-de.png)

## Was anders ist \{#what-is-different}

- **Kein Markt, außer bei einem geprüften Gateway.** Die Edge einer Firma
  zeigt meist keinen Edge-Gateway-Pass, deshalb behandelt jede Box sie als
  inoffiziell; [Offiziell oder nicht](official-edge#official-or-not) erklärt
  die Prüfung. Ihre Zeile im Bereich Mesh zeigt das Warnzeichen, und der
  Bereich Markt sagt: „Der Edge-Gateway, den diese Box gefunden hat, hat die
  Edge-Gateway-Prüfung nicht bestanden. Speicher darüber zu teilen funktioniert;
  Handel braucht ein erreichbares geprüftes LosOS-Edge-Gateway.“ Die eigenen
  Boxen der Firma teilen Speicher und Rechenleistung untereinander
  kostenlos, und dafür ist diese Einrichtung gedacht. Eine Firma, die den Markt
  über ihre eigene Edge will, betreibt darauf das veröffentlichte Gateway-Image
  auf einem Rechner mit TPM und signiert einen Pass dafür; dann zahlt sie den
  Anteil von LosOS wie jedes andere Gateway.
- **Die Firma hält die Schlüssel.** Das Schlüsselpaar des Tunnels, das
  Cluster-Token und die Zulassungsliste der Boxen liegen auf der Edge der
  Firma. Keine Daten und kein Verkehr der Firma gehen an das LosOS-Projekt.
- **Updates kommen weiterhin vom Projekt.** Eine Firma kann ihre Boxen
  stattdessen auf einen Fork zeigen lassen, weil die Quelle der Updates eine
  Einstellung ist.

## Einrichtung \{#setting-it-up}

Die Edge ist ein NixOS-Modul, das mit LosOS ausgeliefert wird,
`nixosModules.edge`. Du installierst den Edge-Server so, wie eine Box
konfiguriert wird, mit einer kurzen Nix-Datei. Sie nennt die öffentliche
Domain, die Boxen, die sich verbinden dürfen, ob die Control Plane des Mesh
laufen soll und ob sich die Edge im LAN ankündigen soll. Die Anleitung für
Betreiber steht in [Edge-Gateway](/in-depth/master-proxy.md) und
[Mesh](/in-depth/mesh.md). Das Repository enthält unter `nix/demo/edge-lan/`
außerdem eine Vorführung genau dieser Einrichtung: zwei Boxen und eine Edge
in einem virtuellen Netz. `run.ts` startet sie, und `CHECKLIST.md` nennt ihre
Schritte der Reihe nach.

![Der Bildschirm eines Edge-Gateway-Rechners aus der Vorführung: Er kündigt sich im Netz an, und die Boxen in diesem Netz finden ihn von selbst.](@site/docs/img/edge-gateway-tty1.png)

Kurz gesagt:

1. Installiere NixOS auf dem Edge-Server und importiere das Modul.
2. Setze `losos.edgeGateway.publicDomain`, trage jede Box mit einer Token-Datei
   unter `losos.edgeGateway.tenants` ein und schalte für das Mesh
   `losos.edgeGateway.cluster.enable` ein.
3. Für eine Edge im eigenen Netz der Firma setzt du `losos.edgeGateway.lan.advertise`
   auf `true`. Die Edge kündigt sich dann per mDNS an, standardmäßig als
   `http://<edge>.local:8443`, und öffnet ihre API für das LAN. Jede Box in
   diesem Netz findet sie ohne Konfiguration.
4. Gib auf jeder Box der Box einen eigenen Namen und schalte **Auch von
   außerhalb erreichbar** ein, beides unter Netzwerk, und schalte dann
   **Dem Mesh beitreten** ein. Die Box meldet sich mit ihrem Tunnelschlüssel
   bei der Edge an, und jede Box startet mit demselben Namen, den die Edge
   nur einmal annimmt. Boxen im selben Netz finden die Edge per mDNS ohne
   Konfiguration. Steht die Edge *nicht* im selben Netz, trag ihre Adresse
   unter Einstellungen → Erweitert in `losos.edgeGateway.registrarUrl` ein.
   mDNS-Ankündigungen gehen nicht über Router hinweg. Eine Adresse im
   Internet muss mit `https://` beginnen; `http://` geht nur in einem
   privaten Netz.

## Die Boxen von der Edge aus verwalten \{#managing-the-boxes-from-the-edge}

Wer die Edge der Firma betreut, kann LosOS Cloud, LosOS Repos und die Apps
ihrer Boxen auf einer Seite der Edge ändern. Ob diese Edge das darf,
entscheidet der Besitzer jeder Box.

1. Öffne auf der Box Einstellungen, dann Mesh, und schalte **Den
   Firmen-Edge diese Box verwalten lassen** ein. Kennt die Box den Namen der
   Edge, zeigt der Schalter ihn. Er ist aus, bis der Besitzer ihn
   einschaltet, und gehört zu der Edge, die die Box in dem Moment nutzt.
   Für eine andere Edge gilt er nie.

   ![Der Bereich Mesh mit eingeschaltetem Schalter, der die Firmen-Edge die Box verwalten lässt.](@site/docs/img/mesh-manage-de.png)

2. Setze auf der Edge `losos.edgeGateway.manage.enable` (ein Edge-Gateway-Rechner
   hat es an). Die Edge erzeugt beim ersten Start einen Verwaltungsschlüssel
   und legt ihn in `/var/lib/losos-registrar/manage-key` ab. Ein
   Edge-Gateway-Rechner zeigt ihn mit der Adresse der Seite auf seinem
   Bildschirm.
3. Öffne `/manage/` unter der Adresse der Edge, zum Beispiel
   `http://<edge>.local:8443/manage/`, und melde dich mit dem Schlüssel
   an. Die Seite listet die Boxen, die die Edge weiterleitet, und öffnet die,
   deren Besitzer den Schalter eingeschaltet hat.
4. Die Seite einer Box hat die Einstellungen von LosOS Cloud und LosOS Repos
   aus dem Bereich Store der Box, die Schalter aus ihrem Bereich KI, ihre
   installierten Apps und die App-Suche.
   Eine Änderung baut die Box neu, wie eine Änderung auf der Box selbst.

![Die Seite einer Box auf der Firmen-Edge: Einstellungen von LosOS Cloud und LosOS Repos, die installierten Apps und die App-Suche.](@site/docs/img/edge-manage-box-de.png)

Die Edge sieht keine Dateien, legt keine Personen an, ändert keine
Passwörter, verleiht den Arbeitsspeicher der Box nicht und ändert Speicher, Sicherungen, Netzwerk und den Schalter selbst nicht. Die Box prüft jeden Aufruf selbst, also kann auch eine veränderte Seite auf der Edge nicht mehr tun. Nur eine Edge im eigenen Netz der Box kann
sie verwalten, nie die LosOS-Edge: LosOS verwaltet keine fremde Box. Schaltet
der Besitzer den Schalter aus, lehnt die Box den nächsten Aufruf der Edge ab.

[Webseite der Edge](/in-depth/edge-web-ui.md) beschreibt die Seite vollständig.

## Rechner mit LosOS Desktop \{#losos-desktop-computers}

Die Leute der Firma können sich an ihren Rechnern mit LosOS Desktop mit
Namen und Passwort aus LosOS Login anmelden. Eine Box hinter dem Edge-Gateway
der Firma speichert die Konten der Leute, und ein Administrator dieser Box
verbindet jeden Rechner einmal mit ihr, vom Rechner aus:

```sh
losos-login-bridge fingerprint <box>.local
losos-login-bridge join <box>.local <Fingerabdruck> <dein Name>
```

Vergleiche den Fingerabdruck vor dem Verbinden mit dem, den die Box auf
ihren Einrichtungsseiten zeigt. Das Verbinden fragt nach deinem Passwort für
LosOS Login und klappt nur für jemanden in `losos-admins`. Außerdem muss die
Box über die Edge der Firma im eigenen Netz gehen. Eine Box, die die
LosOS-Edge direkt erreicht, wird abgelehnt.

Die erste Anmeldung einer Person am Rechner legt dort ihr Konto mit
verschlüsseltem Home-Verzeichnis an. Spätere Anmeldungen gleichen Name, E-Mail
und Administratorrechte mit der Box ab, und ein Laptop außerhalb des Büros
meldet sich mit dem Passwort an, das die Box zuletzt angenommen hat. Der
verbundene Rechner liest außerdem alle paar Minuten, solange er im Büronetz
ist, die Liste der Leute von der Box und sperrt die Konten der Leute, die du
hier entfernst oder deaktivierst. Er liest Namen, E-Mail-Adressen, Gruppen und
wer deaktiviert ist, nie ein Passwort.

Einen Rechner nimmst du heraus, indem du ihn mit der Mutation
`joinedComputerRemove(id: "…")` der [API der Box](../reference/api.md)
entfernst. Die Abfrage `joinedComputers` listet die Rechner mit ihrer `id` auf.
Die Konten, die schon auf dem Rechner sind, bleiben und melden sich weiter
offline an. Die Seite des Rechners beschreibt [Company
accounts](https://losos-project.github.io/desktop/company) in der Dokumentation
von LosOS Desktop.

## Für wen das ist \{#who-this-is-for}

Für kleine Firmen, die die Einrichtung „eine Box pro Team, ein Pool für
alle“ wollen, ohne dass Daten die Firma verlassen. Du brauchst jemanden,
der einen NixOS-Server betreiben kann. In dieser Form soll LosOS verkauft
werden.
