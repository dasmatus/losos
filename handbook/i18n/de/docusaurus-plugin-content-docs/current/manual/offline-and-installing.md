---
title: Offline und die Web-App installieren
sidebar_position: 1.6
slug: /manual/offline-and-installing
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import {AppStores} from '@/components/get-app';

# Offline und die Web-App installieren

Die Web-App der Box lässt sich wie eine App auf deinem Computer oder Telefon
installieren, und sie speichert ihre Seiten im Browser, sodass sie sich
auch öffnen lassen, wenn die Box nicht erreichbar ist.

## Installieren \{#installing-it}

- **Chrome, Edge und andere Chromium-Browser.** Wenn der Browser die
  Web-App installieren kann, bietet ein Banner oben auf der Seite **LosOS
  installieren** an. Wähle **Installieren**, oder nutze die
  Installationsschaltfläche des Browsers in der Adressleiste.
- **Safari auf iPhone und iPad.** Tippe auf **Teilen** und dann auf
  **Zum Home-Bildschirm**. Das Banner auf der Seite sagt dasselbe.
- **Firefox** installiert Web-Apps auf dem Desktop nicht. Die Web-App
  funktioniert in einem Tab wie bisher.

Dieser Browser speichert, dass du das Banner geschlossen hast.

## Was offline funktioniert \{#what-works-offline}

Wenn du die Web-App zum ersten Mal öffnest, während die Box erreichbar
ist, speichert der Browser ihre Seiten. Danach öffnen sich die Seiten
weiterhin, wenn die Box nicht erreichbar ist, und ein Banner oben zeigt
**Offline**. Der Browser prüft, ob die Box wieder erreichbar ist, und das
Banner verschwindet von selbst, sobald sie es ist.

![Die Übersicht im Offline-Zustand mit einem Offline-Banner oben, dem Hinweis, dass gespeicherte Seiten weiter öffnen, einer Schaltfläche zum erneuten Versuch und der Offline-Anzeige unten in der Seitenleiste.](@site/docs/img/offline-banner-de.png)

Offline öffnet sich die Web-App für die Person, die sich zuletzt an dieser
Box angemeldet hat. Sie speichert nur, wer das war, nie ein Passwort oder einen
Schlüssel, und löscht es bei der Abmeldung. Wer sich in diesem
Browser nicht angemeldet hat, sieht die Anmeldeseite, die die Box braucht.

Offline zeigen die Seiten, was der Browser gespeichert hat. Alles, was
neue Daten von der Box anfordert, wartet, bis sie wieder erreichbar ist.

## Offline-Dokumente \{#offline-documents}

Geöffnete Dokumente werden in diesem Browser gespeichert, getrennt nach Box
und Person. Wenn die Box nicht erreichbar ist, öffnet sich die gespeicherte
Kopie.

Änderungen im Offline-Modus werden in einer Warteschlange gespeichert und
gesendet, sobald die Box wieder antwortet. Browser mit Background Sync
können sie im Hintergrund senden, andere senden sie bei erneuter Verbindung.
Ein kleiner Status zeigt, was wartet, was gesendet wird und ob es Konflikte
gibt.

Wenn jemand anderes ein Dokument geändert hat, während du offline warst,
wird das Original nicht überschrieben. Deine Offline-Version wird daneben
unter einem neuen Namen wie `name (offline copy from <date>).ext`
gespeichert. Nichts, was bereits auf der Box ist, wird gelöscht.

Beim Abmelden werden gespeicherte Dokumente und noch nicht gesendete
Änderungen in diesem Browser gelöscht.

## Die installierte Web-App und die LosOS-App \{#the-installed-web-app-and-the-losos-app}

Die installierte Web-App und ein Browser-Tab sind dieselbe Web-App mit
denselben Offline-Seiten. Die LosOS-App ist für alle, die beim Arbeiten
auch synchronisieren möchten: Sie hält Dateien über `losos` mit der Box
synchron.

## Die LosOS-App auf dem Computer \{#the-losos-app-on-a-computer}

Unter Linux liegt die App im **Flatpak-Remote von LosOS**: Füge das Remote
einmal hinzu, und die App installiert und aktualisiert sich wie jede andere
Flatpak-App. Jedes Release enthält die LosOS-App für Linux, Windows und Mac
auch auf der Release-Seite unter **Assets**.

<Tabs groupId="computer">
<TabItem value="flatpak" label="Linux · Flatpak von LosOS" default>

<AppStores device="linux" />

Füge das Remote hinzu und installiere die App:

```sh
flatpak remote-add --if-not-exists --user losos https://losos.dasmat.us/flatpak/losos.flatpakrepo
flatpak install --user losos us.dasmat.losos.companion
```

Das Remote bringt die Freedesktop-Laufzeitumgebung mit, die die App braucht,
also geht die Installation auch ohne ein Flathub-Remote, und
`flatpak update` holt neue Versionen.

Als Flatpak kann die App in deinen Download-Ordner und in `LosOS boxes` in
deinem Benutzerordner schreiben und in keinen anderen deiner Ordner. Die
Dateien jeder Box liegen in `LosOS boxes` in einem eigenen Ordner, und die App
gleicht sie ab, solange sie offen ist. Sie richtet weder `losos` noch deine
anderen Programme ein; das macht das AppImage.

Oder lade `losos-app-linux-x86_64-<version>.AppImage` herunter, mach die
Datei ausführbar (`chmod +x`) und starte sie. Alles, was sie braucht, steckt
in der Datei, also startet sie auf jedem 64-Bit-Linux mit glibc 2.35 oder
neuer (Ubuntu 22.04, Debian 12 und später), ohne dass du etwas installierst.
Wo FUSE fehlt, etwa in einem Container, starte sie mit
`--appimage-extract-and-run`.

</TabItem>
<TabItem value="windows" label="Windows">

Lade `losos-app-windows-x86_64-<version>.exe` herunter und starte sie;
installiert wird nichts. Sie ist noch nicht codesigniert: Wenn SmartScreen
sie stoppt, wähle **Weitere Informationen**, dann **Trotzdem ausführen**.

</TabItem>
<TabItem value="mac" label="Mac">

Öffne `losos-app-macos-<version>.dmg` und zieh LosOS in den Ordner
Programme. Sie ist noch nicht notarisiert: Klicke beim ersten Mal mit der
rechten Maustaste darauf, wähle **Öffnen** und dann noch einmal **Öffnen**.

</TabItem>
</Tabs>

### Den Computer aus der App einrichten \{#set-up-from-the-app}

Unter 64-Bit-x86-Linux richtet die App, außer als Flatpak, auch `losos` ein, den
[Terminal-Client](terminal), und benutzt ihn für dich. Wähle deine Box,
vergleiche ihr Zertifikat und melde dich einmal bei LosOS Login an. Die App
hat dann:

1. `losos` aus dem neuesten Release nach `~/.local/bin` geladen und gegen
   die veröffentlichte Prüfsumme geprüft, falls in deinem `PATH` noch kein
   `losos` liegt, das dies kann;
2. `losos` angemeldet, so wie `losos auth login`, mit der Anmeldung im
   Schlüsselbund des Desktops;
3. ihr eigenes Fenster mit derselben Anmeldung angemeldet.

Danach kommt **Diesen Computer einrichten** mit je einem Schalter für LosOS
Repos, LosOS Cloud und die gefundenen KI-Werkzeuge. **Einrichten** führt
`losos repos setup`, `losos cloud setup` und `losos agents install` für
alles aus, was eingeschaltet bleibt. Alle benutzen die Anmeldung, die du
erlaubt hast, LosOS Login fragt also nicht noch einmal.

**Diesen Computer einrichten** bleibt in der App auf der Übersicht, neben
**Terminal-Client verwenden**, das `losos` in deinem Terminal öffnet. In der App verweisen auch
dein Konto, die Geräteseite von LosOS Cloud und ein leeres Repository in
LosOS Repos darauf.

Lässt sich `losos` nicht laden oder erreicht es den Schlüsselbund nicht, sagt
die App warum. **Ohne ihn öffnen** öffnet die Box, und LosOS Login fragt im
Fenster. Unter Windows und auf dem Mac öffnet die App die Box immer so, denn
dafür gibt es noch kein `losos`.

![Diesen Computer einrichten in der LosOS-App: LosOS Repos, LosOS Cloud und die KI-Werkzeuge, jeweils mit Schalter.](@site/docs/img/app-set-up-de.png)

### Deine Dateien auf diesem Gerät \{#sync-with-the-app}

**Dateien mit diesem Gerät abgleichen** unten in der Seitenleiste der App hält
den Ordner `LosOS` in deinem Benutzerordner mit deinen Dateien in LosOS Cloud
gleich, in beide Richtungen. Das geht unter Linux, Windows und auf dem Mac,
beginnt nach jeder Anmeldung am Computer von selbst und läuft auch bei
geschlossener App weiter. Das Flatpak nimmt stattdessen `LosOS boxes` und
gleicht ab, solange es offen ist. Die Seitenleiste zeigt den Stand, ein Klick darauf
öffnet den Ordner, und **Abgleich beenden** hört auf und lässt die Dateien
liegen.

Eine auf beiden Seiten geänderte Datei bleibt doppelt: die der Box unter ihrem
Namen, deine unter einem Namen wie `notes (laptop 2026-12-22 16.30).md`. Eine
im Ordner gelöschte Datei landet im Papierkorb der Cloud. Fehlt der ganze
Ordner, etwa weil ein Laufwerk nicht angeschlossen ist, hält der Abgleich an
und löscht nichts.

Ein anderes Konto derselben Box bekommt einen eigenen Ordner, zum Beispiel
`LosOS (jana)`, damit die Dateien des einen nie zum anderen gelangen.

Unter Windows hat der Ordner im Explorer einen eigenen Eintrag **LosOS**, und
jede Datei zeigt, ob sie auf der Box gleich ist. Mit einem Rechtsklick und
**Speicherplatz freigeben** bleibt sie nur auf der Box; beim Öffnen wird sie
wieder heruntergeladen. **Abgleich beenden** lädt vorher alle solchen Dateien
herunter.

Jedes Gerät hat in LosOS Cloud unter **Geräte** einen Eintrag; wer ihn dort
löscht, beendet den Abgleich. Dasselbe macht
[`losos sync`](terminal#keep-a-folder-in-sync) im Terminal.

![Die LosOS-App: die Fensterknöpfe oben rechts, der Stand des Abgleichs unten in der Seitenleiste.](@site/docs/img/app-sync.png)

### Das Fenster der App \{#the-apps-window}

Die App richtet sich nach den Einstellungen deines Computers.

- **Mac.** In der Menüleiste stehen die Seiten der Seitenleiste unter **Gehe
  zu**, die Suche unter **Bearbeiten**, Seitenleiste und Zoom unter
  **Darstellung** und der abgeglichene Ordner unter **Ablage**. Eine App wie
  LosOS Office hat ein eigenes Menü, solange sie offen ist. Ab macOS 26 ist die
  Seitenleiste aus Liquid Glass und folgt dem Regler in den
  Systemeinstellungen.
- **Windows und Linux.** Die Fensterknöpfe sind oben rechts. Unter Linux
  richten sie sich nach dem Desktop: nach seiner Anordnung der Knöpfe und
  seinem Symbolthema, und wo er eigene zeichnet, gibt es keine.
- **Größe.** Die App folgt der Textgröße von Windows, vom Linux-Desktop und vom
  Handy. **Strg** mit **+**, **-** und **0** (auf dem Mac **Cmd**) macht die
  Seite größer oder kleiner.

## Die LosOS-App auf dem Handy \{#the-losos-app-on-a-phone}

Auf Android liegt die App im **LosOS-Repository bei F-Droid**, und auf iPhone
und iPad in der **LosOS-Quelle bei AltStore**, sodass jeder Store sie aktuell
hält. Jedes Release enthält die LosOS-App für Android und für iPhone und
iPad auch auf der Release-Seite unter **Assets**.

<Tabs groupId="phone">
<TabItem value="fdroid" label="Android · F-Droid" default>

<AppStores device="android" />

1. Wenn du F-Droid noch nicht hast, installiere es von
   [fdroid.org](https://f-droid.org).
2. Drücke auf dem Handy oben **Zu F-Droid hinzufügen** und bestätige. Oder
   öffne in F-Droid **Einstellungen**, dann **Repositories**, dann das **+**
   und gib die Adresse `https://losos.dasmat.us/fdroid/repo` mit dem
   Fingerabdruck
   `C130ED3DB3560E2EEC370655C3C809B309337AD3AA0C656259556D3DE461D9C8`
   ein (veröffentlicht unter
   [losos.dasmat.us/fdroid/repo/fingerprint.txt](https://losos.dasmat.us/fdroid/repo/fingerprint.txt)).
3. Suche nach **LosOS** und installiere sie. F-Droid bietet dann ihre
   Updates an.

Oder lade `losos-android-<version>.apk` aus einem Release herunter und öffne
es. Android fragt einmal, ob du Installationen aus deinem Browser oder
Dateimanager erlaubst, und die Updates sind dann manuell.

</TabItem>
<TabItem value="altstore" label="iPhone und iPad · AltStore">

<AppStores device="apple" />

Die App ist nicht im App Store. Installiere AltStore Classic 2.2
oder neuer oder SideStore und drücke auf dem iPhone oder iPad oben den Knopf
dafür. Oder füge die Quelle `https://losos.dasmat.us/altstore.json` im Store
selbst hinzu. Installiere daraus dann **LosOS**. AltStore signiert die App auf deinem Handy
mit deiner eigenen Apple-ID und hält sie aus derselben Quelle aktuell. Mit
einer kostenlosen Apple-ID muss AltStore die App alle sieben Tage erneuern;
das macht es selbst, solange dein Computer mit AltServer im selben Netz ist.

</TabItem>
</Tabs>

Wenn sich die App zum ersten Mal mit einer Box verbindet, zeigt sie den
Fingerabdruck ihres Zertifikats. Vergleiche ihn mit dem unter **Zugriff** in
der Weboberfläche der Box, bevor du **Sie stimmen überein** wählst.

**Dateien mit diesem Gerät abgleichen** steht auch auf dem Handy in der
Seitenleiste.

- **Android.** Deine Dateien erscheinen auch in der Dateien-App und in der
  Dateiauswahl jeder App unter **LosOS**. Dort lassen sie sich öffnen, ändern,
  hinzufügen und löschen. Solange der Abgleich läuft, zeigt Android eine
  Benachrichtigung.
- **iPhone und iPad.** Deine Dateien liegen in der Dateien-App unter **Auf
  meinem iPhone**, **LosOS**. Bei geschlossener App entscheidet iOS, wann
  abgeglichen wird.
