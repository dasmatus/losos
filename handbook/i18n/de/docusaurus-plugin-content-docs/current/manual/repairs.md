---
title: Reparaturen mit OpenCode
sidebar_position: 3.3
slug: /manual/repairs
---

# Reparaturen mit OpenCode

Wenn eine App oder ein Dienst aus dem Store nicht startet, kann die Box
die Compose-Datei ausprobieren, die sein Projekt veröffentlicht. Hilft sie
nicht, kann sie [OpenCode](https://opencode.ai) fragen, was an den
Einstellungen falsch ist, sie ändern und es noch einmal versuchen. OpenCode ist ein Programm, das ein
Sprachmodell fragt. Eine andere Aufgabe hat es in LosOS nicht.

Das ist **aus**, bis ein Administrator es einschaltet, und zwar aus einem
Grund: Das Modell läuft nicht auf deiner Box. OpenCode betreibt es, also
verlässt etwas über den defekten Dienst die Box. Die nächsten Abschnitte
sagen, was das ist und was es nie ist.

## Einschalten \{#turning-it-on}

Reparaturen brauchen zwei Schalter unter **Einstellungen → KI**:

1. **Alle KI ausschalten** muss aus sein. Solange es an ist, läuft OpenCode
   nie, und im Store gibt es keinen Knopf „Reparieren“.
2. **Defekte Dienste mit OpenCode reparieren** muss an sein.

Mit **Reparaturen von selbst starten** repariert die Box einen Dienst, sobald
er nicht funktioniert. Ohne den Schalter wartet sie, bis du im Store neben dem
Dienst auf **Reparieren** drückst.

```sh
losos options set ai.disable false
losos options set repair.enable true
losos options set repair.automatic false   # nur wenn ich auf Reparieren drücke
```

Das Edge-Gateway einer Firma kann Reparaturen auf einer Box nicht einschalten.
Das können nur die eigenen Administratoren der Box.

## Zuerst die Datei des Projekts \{#the-projects-own-file-comes-first}

Die meisten Projekte veröffentlichen eine Compose-Datei. Bevor ein Modell
gefragt wird, sucht die Box sie in der Beschreibung des Images auf Docker Hub
und dann im Repository des Projekts auf GitHub. Beide erfahren den Namen des
Images und sonst nichts.

Die Box führt so eine Datei nie aus, wie sie ist. Sie liest sie zuerst ganz
und lässt sie liegen, wenn etwas darin den Schutz der Box umgehen würde: mehr
Rechte, ein Gerät, Prozesse oder Ordner des Hosts, der Socket von Docker, ein
Befehl, der nach dem Host greift, oder eine Einstellung von Compose, die die
Box nicht kennt. Auch eine Datei, die andere Dateien neben sich braucht, bleibt
liegen.

Aus einer Datei, die das besteht, übernimmt die Box, wie das Programm
eingerichtet wird. Deine Passwörter, Adressen, Daten und Version behält sie.
Für Beispielpasswörter erzeugt sie neue, und Einstellungen, die das Anmelden
ausschalten, lässt sie weg. Das Ergebnis geht durch dieselbe Prüfung wie eine
Datei, die du im Editor schreibst.

Funktioniert der Dienst danach, läuft er nach dieser Datei, und die Liste
**Reparaturen** verlinkt die Seite, von der sie ist. Wenn nicht, gelten wieder
die alten Einstellungen, und als Nächstes wird OpenCode gefragt. Diese Suche
fragt kein Modell, deshalb halten die Limits unten sie nicht auf. Für dieselben
Einstellungen läuft sie einmal am Tag.

## Private Images werden nie gesendet \{#private-images-are-never-sent}

Bevor irgendetwas davon beginnt, sieht sich die Box jedes Image an, das der Dienst
benutzt. Sie fragt dessen Registry ohne Konto danach, wie ein Fremder. Die
Reparatur geht nur weiter, wenn die Registry eine der öffentlichen hier unten
ist **und** sie einem Fremden antwortet:

Docker Hub, GitHub, Quay, GitLab, Microsoft, die öffentliche Galerie von
Amazon, Google, Kubernetes, LinuxServer.io und Codeberg.

Als privat gilt ein Image aus jeder anderen Registry, eines, das ein Konto
braucht, eines, das auf der Box gebaut wurde, und eines, zu dem die Registry
keine klare Antwort gab. Die Datei des Projekts wird dann nicht gesucht, und
OpenCode startet nicht und erfährt nichts über den Dienst, nicht einmal seinen
Namen. Kein Schalter ändert das.

## Was OpenCode bekommt \{#what-opencode-gets}

- Die Einstellungen des Dienstes: Images, Variablen, Befehle, Ports und die
  Ordner im Container.
- Die Fehlerzeilen seines Protokolls.

Die Box nimmt Passwörter, Schlüssel, Adressen, Rechnernamen, Mailadressen und
die von dir gewählten Namen heraus und setzt Platzhalter ein. Von Variablen,
die privat aussehen, wird nicht der Wert gesendet, nur dass sie gesetzt sind.
Hast du das Protokoll des Dienstes für LosOS Tag anders als öffentlich
eingestuft, bleibt es auf der Box.

Die kostenlosen Modelle werden von mehreren Firmen betrieben. Die
[Liste](https://opencode.ai/docs/zen) von OpenCode sagt, welche davon Fragen
behalten oder damit trainieren. Die Box fragt zuerst die, die beides nicht
tun. Sind diese an ihrem Limit, fragt sie die anderen.

## Was es ändern darf \{#what-it-may-change}

OpenCode hat keinen Zugriff auf die Box. Es läuft in einem eigenen Container,
in dem nichts von der Box ist, und kann nur im Web suchen und lesen. Es
schlägt Änderungen vor, und die Box macht sie, wenn sie erlaubt sind:

- eine Variable, den Befehl, die Zustandsprüfung und den Port der Seite;
- bei einer App die Version eines Images, solange die App noch keinen
  Datenordner hat, und wo ein Datenordner im Container liegt.

Es darf weder Anmeldung noch Verschlüsselung ausschalten, dem Dienst mehr
Rechte geben oder ihn an eine Adresse schicken, die vorher nicht da war. Fehlt
ein Passwort, erzeugt die Box selbst eines, und OpenCode sieht es nie.

Dann startet die Box den Dienst mit den neuen Einstellungen und beobachtet ihn
zwei Minuten. Funktioniert er weiterhin nicht, gelten wieder die alten.

## Limits \{#limits}

Ein Dienst bekommt drei Versuche am Tag, und die Box fragt OpenCode höchstens
20-mal am Tag. Die kostenlosen Modelle haben eigene Limits. Lehnt eines ab oder
antwortet nicht, fragt die Box das nächste. Lehnen alle ab, wartet sie so
lange, wie sie sagen, und der Store zeigt, bis wann.

## Selbst reparieren \{#repairing-it-yourself}

Die Liste **Reparaturen** im Store sagt, wie jeder Versuch ausging, warum der
Dienst nicht startete und was geändert wurde. Konnte oder durfte die Box einen
Dienst nicht reparieren, sagt der Grund oft, was von Hand zu ändern ist.

**Bearbeiten** neben dem Dienst und unter einem Versuch, der nicht half,
öffnet seine [Compose-Datei](apps#edit-a-compose-file). Speicherst du die
Datei einer App, während eine Reparatur läuft, bleibt deine Version, und die
Box stellt die alte nicht wieder her. Einen Store-Dienst, der nach einer
eigenen Datei läuft, repariert die Box nicht, egal ob du sie geschrieben hast
oder eine Reparatur sie vom Projekt übernommen hat. Der Editor kann zu den
Einstellungen des Stores zurückgehen.
