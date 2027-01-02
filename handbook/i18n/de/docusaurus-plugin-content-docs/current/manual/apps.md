---
title: Die Apps
sidebar_position: 4
slug: /manual/apps
---

# Die Apps

## LosOS Cloud \{#losos-cloud}

Deine Dateien, Fotos, Kalender, Kontakte und Boards, unter
`https://<address>/cloud/`. Jeder, der sich mit LosOS Login anmelden kann
([Anmelden](sign-in-and-spare-key)), hat eigene. Die LosOS-App
synchronisiert mit ihm, und Kalender-Apps erreichen ihn
über CalDAV und CardDAV. Die Einzelheiten stehen in
[LosOS Cloud](losos-cloud). Auf der Übersicht öffnen ihn die Kacheln
**Dateien** und **Fotos**.

## LosOS Repos \{#losos-repos}

Deine Repositorys, unter `http://<address>/git/<konto>/<repository>.git`.
LosOS Repos ist der eigene Git-Server der Box. Wen LosOS Login kennt, hat
darin ab dem ersten Besuch ein Konto, unter demselben Namen. Ein Rechner
klont und pusht mit einem eigenen Token, das git als Passwort abfragt:
`losos repos setup` erstellt eines ([Der Terminal-Client](terminal)). Die
eigene Konfiguration der Box ist das private Repository
`notshared/losos-config` ([Administration](../in-depth/administration)).
Clone-Adressen verwenden die Adresse, unter der du die Box geöffnet hast.
Schalte es im Bereich
**Store** ab, wenn die Box nicht für Code gedacht ist.

## LosOS Sheets

Eine Tabelle, die zugleich eine Datenbank ist, unter
`https://<Adresse>/sheets`. Eine `mdx`-Spalte wird mit dem Sanitizer des Geräts gerendert.
Excel-Dateien lassen sich importieren, und eine Arbeitsmappe wird als
`.sheets`-Datei (tar.xz) exportiert. Details unter [LosOS Sheets](sheets).

## Der Bereich Store \{#the-apps-pane}

**Store** in der Seitenleiste beginnt mit deinen eigenen Apps, den Apps, die
auf der Box laufen, ein paar Dingen zum Hinzufügen und den Einstellungen von
LosOS Cloud und LosOS Repos. **App erstellen** steht oben. Alles andere hat
unter Store in der Seitenleiste eine eigene Seite:

- **Installiert** listet alles, was aus dem Store kam, wohin und wann.
- **MCP / Assistenten** enthält Add-ons für die Assistenten.
- **Systemdienste**, **Automatisierung**, **Dateien** und **Medien** enthalten
  Dienste, die die Box ausführen kann. **Systemdienste** zeigt alle, nach
  ihrem Zweck gruppiert.
- **Fähigkeiten** und **Vorlagen** enthalten Anleitungen für die Assistenten
  und Dokumente für LosOS Office.
- **Teilen** enthält die Fähigkeiten und Einstellungen, die Leute auf der Box
  geteilt haben.

Über alles hinweg suchst du mit der Suche der Box (`Strg` + `Umschalt` + `P`).
Die Liste der Dienste gehört zu LosOS und ist auch ohne Internet da. Die Listen
der Add-ons und Fähigkeiten kommen aus dem Internet, und die Box behält sie. Antwortet eine
Quelle nicht, zeigt die Seite sofort den Rest und nennt die Quelle, die sie
nicht lesen konnte, mit **Erneut versuchen**.

![Der Store: deine Apps, die Apps auf der Box, mehr zum Hinzufügen und die Seiten unter Store in der Seitenleiste.](@site/docs/img/apps-de.png)

## Add-ons und Dienste \{#add-ons-and-services}

Der Store hat Add-ons für die Assistenten (MCP-Server) und, für
Administratoren, Dienste. Aufgeführt wird nur, was die Box
selbst ausführen kann: ein Paket von npm, PyPI oder crates.io oder ein Image.
Jedes läuft in einem eigenen Container, sofern nicht anders gewählt als Konto `notshared`, ohne
zusätzliche Rechte und mit einem eigenen Ordner.

Die Dienste stammen aus der Liste auf
[awesome-selfhosted.net](https://awesome-selfhosted.net), deren Namen und
Beschreibungen unter
[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) stehen. Die
Spalte Autor führt zu dem Konto auf GitHub oder einer anderen Plattform, unter
dem der Quellcode des Dienstes liegt. Jeder
wurde so gestartet, wie eine Box ihn startet, und nur die, deren Seite
geantwortet hat, werden angeboten. Ein Dienst fehlt, wenn eine LosOS-App
dieselbe Aufgabe hat, etwa Dateiabgleich, Chat, Mail, Git-Hosting, Notizen,
Fotos oder Office-Dokumente, und wenn er einen Port braucht, den LosOS nutzt.

Ein Add-on, das in einen Assistenten installiert ist, ist dessen Werkzeug.
Eines, das auf der ganzen Box installiert ist, ist ein Werkzeug aller
Assistenten.

Ein Dienst fragt, unter welchem Konto er läuft. **Du** (`notshared`) ist
voreingestellt und immer da: Seine Dateien liegen in deinem eigenen
verschlüsselten Ordner. **Mesh** (`shared`) steht zur Wahl, solange die Box
ihren Speicher in einem Mesh teilt, und **Lokale Gateways** (`kindashared`),
solange sie mit den Gateways ihres eigenen Netzwerks teilt; die Dateien des
Dienstes liegen dann im Ordner dieses Kontos. Eine Seite, die aus ist, kannst
du nicht wählen, und die Box lehnt sie auch ab. Geht eine Seite später aus,
halten ihre Dienste an und starten wieder, wenn sie zurückkommt. Ein Dienst
läuft auf dem eigenen [Docker](../in-depth/docker.md) dieses Kontos. Add-ons
laufen immer als `notshared`. Ein Dienst mit einer Webseite bekommt wie eine App
einen Port aus `losos.apps.ports`, und du öffnest ihn unter
[Apps und Dienste](#installed-apps).

Add-ons kommen aus der Community, deshalb werden sie nur installiert und
ausgeführt, solange die Box einen offiziellen Edge direkt erreicht. Hinter
einem lokalen Edge-Gateway oder ganz ohne Edge kannst du die Liste ansehen,
aber nichts daraus installieren, und die Assistenten rufen bereits installierte
Add-ons nicht auf. Dienste und Skills brauchen den Edge nicht.

## Einstellungen für alle \{#settings-for-everyone}

Am Ende der ersten Seite des Store haben LosOS Cloud und LosOS Repos je einen
ausklappbaren Abschnitt mit den Einstellungen, die für jedes Konto in dieser
App gelten.

Für LosOS Cloud: wie viele Tage der Papierkorb eine gelöschte Datei behält.
Ein leeres Feld behält sie 30 Tage.

Für LosOS Repos: ob nur angemeldete Konten überhaupt etwas sehen, ob ein
neues Repository privat, öffentlich oder wie das letzte des Kontos beginnt
und ob ein Push in ein noch nicht vorhandenes Repository es anlegt.

![Der Store mit den Einstellungen für alle in LosOS Cloud und LosOS Repos.](@site/docs/img/apps-site-settings-de.png)

Drücke **Anwenden**, um sie zu übernehmen, wie bei jeder anderen
Einstellung. Die Box setzt sie bei jedem Start der App erneut, sodass eine
Änderung in der App selbst nicht hält. Die eigenen Einstellungen jedes
Kontos bleiben in der App.

## Apps und Dienste \{#installed-apps}

Jede App auf der Box läuft als Stack auf dem Docker des Kontos, dem sie
gehört, nie als root. Ein Update, das nicht funktioniert, geht von selbst auf
die vorherige Version zurück. Eine App im LosOS-App-Format
([App-Format](../in-depth/app-format)) läuft als `notshared`, auf der
Seite der Platte, die dem Besitzer gehört.

- Sie bekommt keine zusätzlichen Rechte und keinen Zugriff auf einen Cluster.
- Ihr Speicher sind Ordner unter `/home/<user>/data/apps/<name>`. Teilen
  mindestens drei Boxen ihren Speicher, liegen diese Ordner
  [auf drei Boxen](../in-depth/docker-volumes.md#apps), von deiner
  verschlüsselt.
- Sie bekommt einen eigenen Port aus `losos.apps.ports`, standardmäßig
  30000 bis 30099, und nur dein lokales Netz erreicht ihn. Der Port öffnet
  sich, sobald die App läuft, und schließt sich, wenn sie stoppt.

**Apps und Dienste** auf der ersten Seite des Store listet jede App und jeden
Dienst aus dem Store mit Zustand und Konto.

- Der Zustand ist **Wird installiert**, **Startet**, **Läuft**,
  **Funktioniert nicht** oder **Gestoppt**, und die Liste folgt ihm ohne
  Neuladen. Zeige auf **Funktioniert nicht**, um den Grund zu lesen.
- **Öffnen** geht zur Seite der App oder des Dienstes, auf einem eigenen Port
  der Adresse, die du gerade nutzt. Es ist da, solange sie läuft und eine
  Seite hat.
- **Bearbeiten** öffnet die [Compose-Datei](#edit-a-compose-file) des Eintrags.
  Einen Dienst können nur Administratoren bearbeiten.
- Die Nadel heftet den Eintrag in der Seitenleiste unter **Angeheftet** an
  ([Angeheftete Einträge](admin-pages#pins)).
- **Entfernen** nimmt den Eintrag von der Box. Bei einer App fragt es zuerst.
  Der Datenordner bleibt, so findet eine Installation unter demselben Namen
  die Daten wieder. Einen Dienst können nur Administratoren entfernen.

Solange nichts in der Liste steht, wird sie nicht gezeigt. Die Seite
**Installiert** und die Suche der Box zeigen denselben Zustand und dieselbe
Seite.

### Eine Compose-Datei bearbeiten \{#edit-a-compose-file}

Eine Compose-Datei legt fest, welches Image eine App oder ein Dienst ausführt,
mit welchen Einstellungen und welchen Ordnern. Steht dort **Funktioniert
nicht**, kannst du die Datei selbst korrigieren:

1. Drücke in der Zeile auf **Bearbeiten**. Die Seite zeigt, warum es nicht
   funktioniert, und darunter die Datei. Bei einem Dienst aus dem Store, den
   niemand geändert hat, ist es die Datei, aus der LosOS ihn startet.
2. Ändere die Datei. Der Editor schlägt beim Tippen Schlüssel vor
   ([Hilfe beim Schreiben von Code](../reference/code-editors.md)). Dateien,
   die die Compose-Datei neben sich braucht, haben eigene Tabs; **Datei
   hinzufügen** legt eine an.
3. Die Box prüft den Text, während du schreibst. Würde sie ihn nicht
   ausführen, sagt die Seite warum, und **Speichern und neu starten** ist
   aus.
4. Drücke auf **Speichern und neu starten**.

Startet eine gespeicherte Version nicht, läuft die vorherige weiter, wenn es
eine gab. **Funktionierende Version laden** holt dann die letzte Datei, die
lief, zurück in den Editor.

Ein geänderter Dienst behält deine Datei, bis du **Version aus dem Store
verwenden** drückst. Seine Daten bleiben in beiden Fällen.

Um eine eigene App hinzuzufügen, drücke oben im Store auf **Aus Compose
hinzufügen**, gib ihr einen Namen und schreibe ihre Datei im
[LosOS-App-Format](../in-depth/app-format).

:::warning[Passwörter in der Datei]
Die Datei eines Dienstes kann Passwörter enthalten, die die Box für ihn
erzeugt hat. Nur Administratoren können sie öffnen.
:::

:::note[Apps von älteren Boxen]
Eine Box, die früher Helm-Charts installiert hat, listet sie hier auch. Sie
laufen weiter, und **Entfernen** nimmt sie weg; neu installiert werden sie
über den Store.
Um das Installieren abzuschalten, setze `losos.apps.enable` im Bereich
**Erweitert** auf false.
:::

## Statistik \{#statistics}

**Einstellungen › Statistik** zeigt, wie oft deine installierten Apps
aufgerufen wurden. Du siehst die Anfragen der letzten Stunde, Minute für
Minute, und wie viele davon mit einem Fehler endeten. Du siehst auch, wie
viel die Box gesendet hat und wie lange die langsamsten Antworten gedauert
haben. Jede App steht mit ihrem Port in der Liste. Die Zähler beginnen von
vorn, wenn die Box neu startet.

![Einstellungen › Statistik: Anfragen, Serverfehler, gesendete Daten und offene Verbindungen der letzten Stunde, ein Balken je Minute und die Antworten nach Art.](@site/docs/img/statistics-de.png)

Das Widget **Statistik** zeigt die letzte Stunde auf der Übersicht. Füge es
unter **Widget hinzufügen** hinzu. Ein Klick darauf öffnet die Seite.

## Deine Apps \{#your-apps}

Kleine eigene Apps, eine Einkaufsliste, ein Putzplan, eine Leseliste,
die du beschreibst und die KI auf der Box schreibt
([Mit KI bauen](../in-depth/widget-builder)). Sie stehen unter **Deine Apps**
auf der Seite Store. **App erstellen** öffnet den Editor: Beschreibe die App
im Tab **Mit KI bauen** oder schreibe ihren Code im Tab **Code**. Die
Vorschau daneben ist die echte App, du kannst sie also vor dem Speichern
benutzen. Was du dort eingibst, speichert sie nicht; die gespeicherte App behält
ihre Daten auf der Box. Der Tab **Code** schlägt beim Tippen die Komponenten,
ihre Props und die Messwerte vor und markiert Fehler
([Hilfe beim Schreiben von Code](../reference/code-editors.md)).

Jede gespeicherte App hat eine eigene Seite. Eine App ist eine
React-Komponente aus den LosOS-Komponenten, die die Box beim Speichern prüft
und übersetzt. Sie läuft nur in deinem Browser, in einem abgeschotteten
Rahmen ohne Zugriff auf die Box außer auf ihre eigenen Daten. **Ändern**
öffnet sie wieder im Editor, und **Löschen** entfernt sie von der Box mit
allem, was eingegeben wurde.

Jede App hat außerdem ein eigenes privates Repository in LosOS Repos, nach ihr
benannt (`app-chores` für eine App namens Chores), und jedes Speichern ist
dort ein Commit. **Quelle** auf der Seite der App öffnet es. Klone es, ändere
`app.jsx` und pushe: Innerhalb einer Minute prüft die Box die Änderung wie
beim Speichern, und die App führt sie aus. Lässt sich die Änderung nicht
übersetzen, bleibt die App, wie sie war, ihre Seite sagt warum, und die Box
fügt einen Commit hinzu, der die App zurücksetzt, sodass dein nächstes
`git pull` das ebenfalls zeigt. Dateien, die du ins Repository legst,
bleiben dort, und die Daten der App sind nicht darin. Das Repository bleibt
in LosOS Repos, wenn du die App löschst; lösche es dort, wenn du es nicht mehr
willst. Ist LosOS Repos aus, behält die Box die Versionen selbst.

## Apps, die für die Box gemacht sind \{#apps-made-for-the-box}

Apps können auch als Compose-Datei im
[LosOS-App-Format](../in-depth/app-format) kommen, eine, die du schreibst,
oder eine, die ein Programm für dich schickt. Sie laufen als
`notshared`, stehen unter **Apps und Dienste**, und **Bearbeiten** öffnet ihre
Datei ([Eine Compose-Datei bearbeiten](#edit-a-compose-file)).
