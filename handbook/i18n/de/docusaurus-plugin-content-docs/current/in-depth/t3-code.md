---
title: T3 Code
sidebar_position: 4.55
mdx:
  format: md
---

# T3 Code

[T3 Code](https://t3.codes) ist eine App, mit der du Coding-Agenten wie Claude
Code und Codex im Browser, auf dem Handy oder am Desktop benutzt. Die Agenten
laufen auf einem Computer, der an bleibt, und deine Geräte verbinden sich mit
ihm. Deine Box kann dieser Computer sein: Sie führt T3 Code in eigenen
[virtuellen Maschinen](/in-depth/virtual-machines.md) aus, und du benutzt sie
über [app.t3.codes](https://app.t3.codes) oder die Apps von T3 Code.

Diese Maschinen gehören dir. Sie stehen nicht auf dem Marktplatz, und niemand
bezahlt für sie.

## Was zuerst an sein muss {#what-must-be-on-first}

T3 Code läuft auf denselben Teilen wie die anderen virtuellen Maschinen der
Box, deshalb kommen vier Dinge zuerst:

1. **Ein Edge.** T3 Code funktioniert nur über einen
   [Edge](/in-depth/mesh.md) von LosOS. Solange die Box keinen findet, bleibt
   der Schalter grau, und T3 Code lässt sich nicht einschalten.
2. **Speicher teilen.** Schalte es im Bereich **Markt** ein
   (`losos.sharingMyStorage`).
3. **Ein Mesh.** Die Box muss in einem sein. Tritt im Bereich **Mesh** einem
   bei oder starte dort eins (`losos.cluster.enable`).
4. **Maschinen betreiben.** `losos.vms.host` ist an, solange du es nicht
   ausgeschaltet hast. Du findest es unter **Einstellungen** > **Erweitert**.

Ist eins davon aus, läuft keine Maschine, und die Seite Maschinen sagt, was
fehlt. Die Box braucht außerdem einen Prozessor mit Virtualisierung (VT-x oder
AMD-V), die in den Firmware-Einstellungen eingeschaltet ist.

Eine Box, die 10 Minuten lang keinen Edge erreicht, pausiert das Teilen von
selbst. Die Maschinen sind so lange ausgeschaltet und starten mit ihren
Festplatten wieder, sobald das Teilen zurück ist.

## Einschalten {#turning-it-on}

Öffne **Einstellungen** > **Funktionen**, schalte **T3 Code** ein und wende die
Änderung an. Öffne dann **Maschinen** (in der Seitenleiste unter **Mesh**). Die
Gruppe **T3 Code** zeigt dort jede Maschine und was sie gerade tut:

| Zustand | Bedeutung |
| --- | --- |
| Startet | Die Maschine wird angelegt oder fährt hoch. |
| Wartet auf Anmeldung | Ein Code wartet auf dich. |
| Verbunden | Die Maschine ist bei T3 Connect angemeldet. |
| Fehlgeschlagen | Die Maschine ist stehen geblieben. Die Seite zeigt ihre letzte Meldung, und die Box startet sie wieder. |
| Nicht verfügbar | Das Docker des Mesh antwortet gerade nicht. |

Der erste Start dauert mehrere Minuten. Die Maschine lädt Debian 13 von
`cloud.debian.org`, installiert Node.js und Git aus Debian und lädt T3 Code aus
der npm-Registry. Nichts davon ist in LosOS enthalten, die Box braucht dafür
also eine funktionierende Internetverbindung.

## Anmelden {#signing-in}

1. Warte, bis die Maschine einen Code zeigt, zum Beispiel `BGBW-THGW`.
2. Wähle **Anmeldung öffnen**. Die Seite von T3 öffnet sich in einem neuen Tab.
3. Melde dich bei deinem T3-Konto an, prüfe, ob der Code übereinstimmt, und
   bestätige ihn.

Ein Code gilt 10 Minuten. Verpasst du ihn, erscheint kurz danach von selbst ein
neuer.

**Jede Maschine wird einmal und für sich angemeldet.** Sie bleibt angemeldet,
wenn sie neu startet. LosOS meldet sich nicht für dich an: Es zeigt dir nur den
Code und sieht weder dein T3-Passwort noch dein Konto.

T3 Connect begrenzt, wie viele Maschinen ein Konto verbinden kann. Laut der
[Dokumentation von T3](https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md)
sind es mit einem kostenlosen Konto bis zu 3, mit T3 Chat Pro bis zu 10 und mit
T3 Chat Premier bis zu 100. Deine anderen Computer mit T3 Connect zählen mit,
Handys und Browser nicht.

## Die Agenten {#the-agents}

Drei Agenten für die Kommandozeile stehen in jeder Maschine bereit:

| Agent | Woher er kommt |
| --- | --- |
| Codex | LosOS bringt ihn mit |
| OpenCode | LosOS bringt ihn mit |
| Claude Code | die Maschine lädt ihn bei jedem Start aus der npm-Registry, weil LosOS ihn wegen seiner Lizenz nicht weitergeben darf |

Claude Code kann ein paar Minuten nach der Maschine da sein, und jeder Start
bringt die neueste Version. Codex und OpenCode werden mit LosOS-Updates neuer.
Du kannst als `coder` auch eine eigene Version installieren: `~/.local/bin`
kommt zuerst.

Die Agenten haben eigene Konten. Melde dich bei Claude Code, Codex oder einem
anderen in T3 Code selbst an, auf jeder Maschine einmal, dort unter
**Settings** > **Providers**.

## Wie viele und wie groß {#how-many-and-how-big}

**Anzahl der Maschinen** in der Gruppe T3 Code legt fest, wie viele laufen, von
1 bis 16. Jede ist ein eigener Computer mit eigener Festplatte, eigener
Anmeldung und eigenen Projekten. Die übrigen Größen stehen unter
**Einstellungen** > **Erweitert** und gelten für alle Maschinen:

| Option | Standard | Bereich |
| --- | --- | --- |
| `losos.t3code.machines` | 1 | 1 bis 16 |
| `losos.t3code.cpu` | 2 Prozessoren | 1 bis 16 |
| `losos.t3code.memoryMiB` | 2048 MiB | 1024 bis 65536 |
| `losos.t3code.diskGiB` | 20 GiB | 10 bis 512 |

**Eine Maschine belegt ihre ganze Festplatte schon beim ersten Start**, egal
wie wenig darauf liegt, damit ihr später nicht der Platz ausgeht. Dieser erste
Start braucht eine Zeit lang die doppelte Festplattengröße, weil der Download
neben der fertigen Festplatte liegt, und zusätzlich müssen 8 GiB der Box frei
bleiben: zusammen 48 GiB für eine Festplatte mit 20 GiB. Ist weniger frei,
startet die Maschine nicht und versucht es alle paar Sekunden erneut. Eine neue
Festplattengröße gilt für neue Maschinen. Eine, die ihre Festplatte schon hat,
behält deren Größe.

Maschinen laufen rund um die Uhr, egal welches Rechenfenster die Box hat. Wenn
die Box neu startet, schaltet sie die Maschinen ordentlich aus und danach
wieder ein.

## Was eine Maschine erreicht {#what-a-machine-can-reach}

Eine Maschine erreicht das Internet. Sie erreicht weder die Box noch dein
Heimnetz noch eine andere Maschine, und nichts in deinem Heimnetz erreicht sie.
T3 Connect funktioniert, weil die Maschine die Verbindung selbst aufbaut, die
Box öffnet dafür also keinen Port.

Ein Agent darin kann deshalb auch LosOS Repos und LosOS Cloud auf der Box nicht
benutzen. Nimm für die Projekte, an denen du arbeitest, einen Git-Anbieter im
Internet.

Der Benutzer in der Maschine heißt `coder`. Er darf `sudo` ohne Passwort
benutzen, ein Agent kann also installieren, was er braucht, aber nur in seiner
Maschine.

## Weniger Maschinen und ihre Festplatten {#fewer-machines-and-their-disks}

Eine kleinere Zahl schaltet die Maschinen mit den höchsten Nummern aus.
Schaltest du T3 Code aus, gehen alle aus. In beiden Fällen **bleiben die
Festplatten** mit allem, was darauf ist. Erhöhe die Zahl oder schalte T3 Code
wieder ein, und jede Maschine kommt mit ihrer Festplatte und ihrer Anmeldung
zurück.

Eine Festplatte, die nicht mehr benutzt wird, steht in der Gruppe **T3 Code**
auf der Seite Maschinen. **Löschen** entfernt sie nach einer Rückfrage, und das
lässt sich nicht rückgängig machen. Pushe deine Arbeit vorher. Die Festplatte
einer Maschine, die noch laufen soll, lässt sich nicht löschen.

Dein T3-Konto erfährt nichts von einer gelöschten Festplatte. Um den Platz der
Maschine dort freizugeben, öffne in T3 Code das Kontomenü, wähle **T3 Connect**
und melde sie mit **Deregister** ab.

## API {#api}

Auf der Box, nur für Administratoren:

| Route | Macht |
| --- | --- |
| `GET /api/t3code` | Ob T3 Code an ist, was es blockiert (`sharing` oder `mesh`), jede Maschine mit Zustand, Code und Anmeldeadresse, und die Nummern der aufgehobenen Festplatten |
| `POST /api/t3code/remove` | `{number}`, löscht eine aufgehobene Festplatte; 409, wenn die Maschine laufen soll, gerade noch ausgeht oder keine Festplatte hat |

KI-Werkzeuge, die mit der Box verbunden sind, können die erste Route nicht
aufrufen, weil ihre Antwort den Anmeldecode enthält. Der Code steht auch nicht
im Journal der Box.
