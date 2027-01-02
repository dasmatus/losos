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

### Auf einem freien PC \{#on-a-spare-pc}

Jedes Release hat einen Installer für ein fertiges Edge-Gateway,
`losos-edge-gateway-installer-<Version>.iso`. Er ist für eine Edge in deinem
eigenen Netz gedacht, auf einem PC, der nichts anderes tut.

1. Schreib die Datei auf einen USB-Stick, so wie
   [den Installer der Box](../start/install#steps).
2. Verbinde den PC per Kabel mit dem Netz und starte ihn vom Stick. **Jede
   Festplatte in diesem PC wird gelöscht**, nach einem Countdown von zehn
   Sekunden. Jede Taste hält ihn an.
3. Wenn der Bildschirm meldet, dass das Edge-Gateway installiert ist, zieh den
   Stick ab und drück eine beliebige Taste.
4. Nach dem Neustart zeigt der Bildschirm eine Adresse und einen Schlüssel.
   Öffne die Adresse in einem Browser im selben Netz und melde dich mit dem
   Schlüssel an. Boxen in diesem Netz finden das Gateway von selbst.

Der Installer braucht kein Internet. Das Gateway aktualisiert sich nicht
selbst: Eine neuere Version heißt neu installieren, und das löscht seine
Einstellungen.

![Das Ende der Installation: Das LosOS-Edge-Gateway ist installiert, zieh den Stick ab und drück eine beliebige Taste.](@site/docs/img/edge-installer-done.png)

### Auf einem Server mit NixOS \{#on-a-server-with-nixos}

Die Edge ist auch ein NixOS-Modul, das mit LosOS ausgeliefert wird,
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

Das Edge-Gateway der Firma verwaltet jede Box, die ihm beigetreten ist. Wer es
betreut, ändert die Optionen aller Boxen einmal, auf einer Seite des Gateways, und
jede Box übernimmt sie, auch eine, die aus war oder später beitritt.

1. Setze auf der Edge `losos.edgeGateway.manage.enable` (ein Edge-Gateway-Rechner
   hat es an). Sein Bildschirm zeigt die Adresse seiner Seite und einen
   Einrichtungscode.
2. Öffne diese Adresse, zum Beispiel `http://<edge>.local:8443/manage/`, und
   folge der [Ersteinrichtung](../in-depth/edge-web-ui.md#first-time-setup):
   Tippe den Code ein, lege dein Administratorkonto an und speichere den
   Verwaltungsschlüssel.
3. Öffne auf jeder Box Einstellungen, dann Mesh, und verbinde sie mit dem Gateway.
   Ab dann stehen die Seiten mit ihren Optionen in der Seitenleiste unter **Vom
   Edge verwaltet** und zeigen die Werte nur an.

   ![Die Mesh-Seite einer Box, die dem Edge-Gateway des Büros beigetreten ist, mit der Schaltfläche zum Verlassen.](@site/docs/img/mesh-manage-de.png)

4. Zurück auf der Seite der Edge hält **Einstellungen** die Werte für alle Boxen.
   **Boxen** zeigt, wie weit jede Box ist, und führt zu den Werten und Apps einer einzelnen Box.
5. Füge unter **Administratoren** jede Person hinzu, die das Gateway betreut. Sie
   melden sich dann mit eigenem Namen, Passwort und eigener Authenticator-App an,
   und jede Box zeichnet auf, wer was geändert hat.
6. Füge unter **Personen** die Leute hinzu, die die Boxen nutzen, oder übernimm das
   Konto einer Box auf jede Box. Name, Passwort und Zugriff sind dann auf allen
   Boxen gleich, ebenso die Anmelderegeln, die du dort festlegst.

![Die Einstellungen, die ein Edge-Gateway für seine Boxen hält, in Gruppen nach den Seiten der Box.](@site/docs/img/edge-manage-settings-de.png)

Einen Schalter, der eine beigetretene Box davon ausnimmt, gibt es nicht. Eine Box,
die nicht verwaltet werden soll, verlässt das Gateway auf ihrer Mesh-Seite und
behält die Werte, die sie hat.

Die Edge kann keine Dateien öffnen, kein Passwort, keinen zweiten Faktor und
keinen Wiederherstellungsschlüssel lesen und keine Box löschen. Sie
bewahrt die Hashes der Passwörter der Personen auf, die du dort hinzufügst. Die Box prüft jeden
Aufruf selbst, also kann auch eine veränderte Seite auf der Edge nicht mehr tun.
Nur ein Edge-Gateway im eigenen Netz der Box kann sie verwalten, nie eine
offizielle LosOS-Edge.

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
