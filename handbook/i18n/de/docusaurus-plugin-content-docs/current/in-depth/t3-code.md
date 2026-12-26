---
title: T3 Code
sidebar_position: 4.55
mdx:
  format: md
---

# T3 Code

[T3 Code](https://t3.codes) ist eine App, mit der du Coding-Agenten wie Claude
Code und Codex im Browser, auf dem Handy oder am Desktop benutzt. Mit LosOS
läuft es auf dem [Edge](/in-depth/mesh.md) deiner Boxen, wo du dich einmal
anmeldest. Die Agenten laufen auf den Boxen, auf jeder in einer
[virtuellen Maschine](/in-depth/virtual-machines.md), und jeder neue Agent
startet auf der am wenigsten ausgelasteten. Du benutzt es über
[app.t3.codes](https://app.t3.codes) oder die Apps von T3 Code.

Diese Maschine gehört dir. Sie steht nicht auf dem Marktplatz, und niemand
bezahlt für sie.

## Was zuerst an sein muss {#what-must-be-on-first}

Die Agenten laufen auf denselben Teilen wie die anderen virtuellen Maschinen
der Box, deshalb kommen auf jeder Box vier Dinge zuerst:

1. **Ein Edge.** T3 Code funktioniert nur über einen
   [Edge](/in-depth/mesh.md) von LosOS. Solange die Box keinen findet, bleibt
   der Schalter grau, und T3 Code lässt sich nicht einschalten.
2. **Speicher teilen.** Schalte es im Bereich **Markt** ein
   (`losos.sharingMyStorage`).
3. **Ein Mesh.** Die Box muss in einem sein. Tritt im Bereich **Mesh** einem
   bei oder starte dort eins (`losos.cluster.enable`).
4. **Maschinen betreiben.** `losos.vms.host` ist an, solange du es nicht
   ausgeschaltet hast. Du findest es unter **Einstellungen** > **Erweitert**.

Ist eins davon aus, läuft die Maschine nicht, und die Seite Maschinen sagt, was
fehlt. Die Box braucht außerdem einen Prozessor mit Virtualisierung (VT-x oder
AMD-V), die in den Firmware-Einstellungen eingeschaltet ist.

Eine Box, die 10 Minuten lang keinen Edge erreicht, pausiert das Teilen von
selbst. Die Maschine ist so lange ausgeschaltet und startet mit ihrer
Festplatte wieder, sobald das Teilen zurück ist.

## Einschalten {#turning-it-on}

1. Wer den Edge betreibt, schaltet es dort ein und nennt die Boxen mit ihren
   Kennungen aus `losos.edgeGateway.tenants`:

   ```nix
   losos.edgeGateway.t3code = {
     enable = true;
     boxes = [ "den" "attic" ];
   };
   ```

2. Öffne auf jeder dieser Boxen **Einstellungen** > **Funktionen**, schalte
   **T3 Code** ein und wende die Änderung an.
3. Öffne **Maschinen** (in der Seitenleiste unter **Mesh**). Die Gruppe
   **T3 Code** hat dort eine Zeile für das T3 Code auf dem Edge und eine für die
   Maschine auf dieser Box.

Solange der Edge die Box nicht auf seiner Liste hat, sagt die Seite, dass der
Edge T3 Code noch nicht für diese Box betreibt.

| Zustand | Bedeutung |
| --- | --- |
| Startet | Es wird angelegt oder fährt hoch. |
| Wartet auf Anmeldung | Das T3 Code auf dem Edge hat einen Code für dich. |
| Verbunden | Das T3 Code auf dem Edge ist bei T3 Connect angemeldet. |
| Bereit | Die Maschine nimmt Agenten an. Ist der Edge angemeldet, sagt die Zeile auch, wie viele hier laufen. |
| Fehlgeschlagen | Es ist stehen geblieben und wird wieder gestartet. Die Zeile der Maschine zeigt ihre letzte Meldung. |
| Nicht verfügbar | Das Docker des Mesh antwortet gerade nicht. |

Der erste Start der Maschine dauert 10 bis 30 Minuten, weil sie
[t3os](#what-is-on-the-machine) einrichtet und einmal neu startet. Bis dahin
steht in der Zeile **Startet**. Die Maschine lädt Ubuntu 26.04 von
`cloud-images.ubuntu.com` und ihre Werkzeuge von deren Herstellern, und der Edge
lädt T3 Code aus den Veröffentlichungen seiner Hersteller auf GitHub. Nichts
davon ist in LosOS enthalten, beide brauchen dafür also eine funktionierende
Internetverbindung.

## Anmelden {#signing-in}

1. Warte, bis **T3 Code auf dem Edge** einen Code zeigt, zum Beispiel
   `BGBW-THGW`. Alle genannten Boxen zeigen denselben.
2. Wähle **Anmeldung öffnen**. Die Seite von T3 öffnet sich in einem neuen Tab.
3. Melde dich bei deinem T3-Konto an, prüfe, ob der Code übereinstimmt, und
   bestätige ihn.

Ein Code gilt 10 Minuten. Verpasst du ihn, erscheint kurz danach von selbst ein
neuer.

**Du meldest dich einmal an, auf einer beliebigen der Boxen, und alle sind
angemeldet.** Das bleibt so, wenn eine Box oder der Edge neu startet. LosOS
meldet sich nicht für dich an: Es zeigt dir nur den Code und sieht dein
T3-Passwort nie.

T3 Connect begrenzt, wie viele Computer ein Konto verbinden kann. Laut der
[Dokumentation von T3](https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md)
sind es mit einem kostenlosen Konto bis zu 3. Der Edge zählt als einer, egal wie
viele Boxen für ihn arbeiten.

## Was auf der Maschine ist {#what-is-on-the-machine}

Auf jeder Maschine läuft [t3os](https://github.com/pingdotgg/t3os), ein von T3 für
Programmieragenten eingerichtetes Ubuntu. LosOS bringt t3os 0.0.4 mit, und die
Maschine richtet es beim ersten Start ein. Ein Agent findet dort:

- **Entwicklerwerkzeuge:** Git, die GitHub CLI, Python, Go, Rust, Compiler für C
  und C++, Node.js, pnpm, Bun, ffmpeg, Playwright und mehr.
- **`sudo` ohne Passwort.** Ein Agent installiert, was ihm fehlt.
- **Einen eigenen Bildschirm.** Claude Code und Codex können Google Chrome oder
  eine andere App öffnen, ein Bildschirmfoto machen und Maus und Tastatur
  benutzen. Mit der Sitzung verschwindet der Bildschirm. Du kannst ihn nicht
  selbst öffnen, bitte den Agenten also um ein Bildschirmfoto.
- **Hinweise zur Maschine**, die Claude Code und Codex am Anfang jeder Sitzung
  lesen.

LosOS lässt weg, was ein PC braucht und diese Maschine nicht: den eigenen Server
für T3 Code, weil deiner auf dem Edge läuft, sowie Tailscale, SSH, WLAN und den
neueren Linux-Kernel von t3os. Die Nachricht, die t3os nach einer Installation an
seine Hersteller schickt, ist aus.

t3os fragt einmal am Tag bei GitHub nach, ob es ein neueres t3os gibt. Ein Agent
sagt dir dann Bescheid und aktualisiert die Maschine nur, wenn du zustimmst.

Eine Maschine aus LosOS 0.9.0 behält ihr Debian. Für t3os schalte T3 Code
aus, [lösche die Festplatte](#turning-it-off-and-the-disk) und schalte es wieder
ein.

## Die Agenten {#the-agents}

Drei Agenten für die Kommandozeile stehen auf jeder Box bereit:

| Agent | Woher er kommt |
| --- | --- |
| Codex | LosOS bringt ihn mit |
| OpenCode | LosOS bringt ihn mit |
| Claude Code | die Maschine lädt ihn bei jedem Start aus der npm-Registry, weil LosOS ihn wegen seiner Lizenz nicht weitergeben darf |

Claude Code kann ein paar Minuten nach der Maschine da sein, und jeder Start
bringt die neueste Version. Codex und OpenCode werden mit LosOS-Updates neuer.
Eine eigene Version, die ein Agent in `~/.local/bin` installiert, kommt zuerst.

Die Agenten haben eigene Konten. Melde dich bei Claude Code, Codex oder einem
anderen einmal an, in T3 Code unter **Settings** > **Providers**. Der Edge
behält die Anmeldung, sie gilt also für jede Box. Der eigene Anmeldebildschirm
eines Agenten im Terminal funktioniert nicht.

## Wo ein Agent läuft {#where-an-agent-runs}

Jeder neue Agent startet auf der am wenigsten ausgelasteten Box: der mit der
niedrigsten Last für ihre Prozessoren, wobei auch jeder Agent zählt, der dort
schon läuft. Eine Box, die nicht innerhalb von 5 Sekunden antwortet, wird
übersprungen. **Ein laufender Agent bleibt auf der Box, auf der er gestartet
ist**, und solange er läuft, geht auch eine neue Sitzung desselben Agenten im
selben Projekt dorthin. Die Sitzungen von OpenCode bleiben auf der Box, auf der
sie begonnen haben.

Ein Neustart des Edge beendet die laufenden Agenten. Dateien, die den Edge schon
erreicht hatten, bleiben erhalten.

## Was wo liegt {#what-is-kept-where}

Der Edge behält die Anmeldung bei T3 Code, deine Projekte und die Ordner der
Agenten mit ihren Anmeldungen und ihrem Verlauf. Diese Kopie ist die gültige.
Die Maschine auf der Box hat eine Arbeitskopie. Während ein Agent läuft, gehen
Änderungen in beide Richtungen, und T3 Code sieht eine geänderte Datei, bevor es
sieht, was der Agent als Nächstes sagt.

Nicht übertragen werden `node_modules`, `target`, `.venv`, `__pycache__`,
`.cache` und jeder Ordner mit einer Datei `CACHEDIR.TAG`. Jede Seite legt sie
selbst an. Der erste Build auf einer anderen Box beginnt deshalb ohne sie.

## Wie groß die Maschine ist {#how-big-the-machine-is}

Auf jeder Box läuft eine Maschine. Ihre Größen stehen unter **Einstellungen** >
**Erweitert**:

| Option | Standard | Bereich |
| --- | --- | --- |
| `losos.t3code.cpu` | 2 Prozessoren | 1 bis 16 |
| `losos.t3code.memoryMiB` | 2048 MiB | 1024 bis 65536 |
| `losos.t3code.diskGiB` | 20 GiB | 10 bis 512 |

**Die Maschine belegt ihre ganze Festplatte schon beim ersten Start**, egal
wie wenig darauf liegt, damit ihr später nicht der Platz ausgeht. Dieser erste
Start braucht eine Zeit lang die doppelte Festplattengröße, weil der Download
neben der fertigen Festplatte liegt, und zusätzlich müssen 8 GiB der Box frei
bleiben: zusammen 48 GiB für eine Festplatte mit 20 GiB. Ist weniger frei,
startet die Maschine nicht und versucht es alle paar Sekunden erneut. Eine
fertige Festplatte behält ihre Größe.

Die Maschine läuft rund um die Uhr, egal welches Rechenfenster die Box hat.
Wenn die Box neu startet, schaltet sie die Maschine ordentlich aus und danach
wieder ein.

## Was eine Maschine erreicht {#what-a-machine-can-reach}

Eine Maschine erreicht das Internet. Sie erreicht weder die Box noch dein
Heimnetz noch eine andere Maschine, und nichts in deinem Heimnetz erreicht sie.
Der Edge kommt über den eigenen Tunnel der Box hinein, und die Maschine startet
einen Agenten nur für einen Edge, der sich ausgewiesen hat.

Ein Agent darin kann deshalb auch LosOS Repos und LosOS Cloud auf der Box nicht
benutzen. Nimm für die Projekte, an denen du arbeitest, einen Git-Anbieter im
Internet.

Die Agenten laufen als Benutzer `coder`, der mit `sudo` root werden kann. Ein
Agent kann also alles auf der Maschine lesen und ändern, auch die Dateien und
Anmeldungen der anderen Agenten dort. Die Grenze ist die Maschine: Auch root
erreicht von dort nicht mehr als oben beschrieben.

## Was du vorher wissen solltest {#what-to-know-first}

- **Alle genannten Boxen müssen einer Person gehören.** Wer angemeldet ist, kann
  in der T3-Code-Maschine jeder genannten Box Programme ausführen, und wer eine
  dieser Boxen verwaltet, sieht den Anmeldecode.
- Wer den Edge betreibt, kann die Projekte und die Anmeldungen der Agenten
  lesen, die dort liegen, und in diesen Maschinen Programme starten. Die
  Maschinen erreichen weiterhin weder deine Boxen noch dein Heimnetz.
- Eine genannte Box muss selbst mit diesem Edge verbunden sein, nicht über einen
  anderen.

## Ausschalten und die Festplatte {#turning-it-off-and-the-disk}

Schaltest du T3 Code aus, geht die Maschine aus. **Ihre Festplatte bleibt**:
Schalte T3 Code wieder ein, dann benutzt die Maschine sie wieder. Deine Projekte
liegen auf dem Edge, nicht nur auf dieser Festplatte.

Solange T3 Code aus ist, zeigt die Gruppe **T3 Code** auf der Seite Maschinen
die Festplatte. **Löschen** entfernt sie nach einer Rückfrage, und das lässt sich
nicht rückgängig machen.

## API {#api}

Auf der Box, nur für Administratoren:

| Route | Macht |
| --- | --- |
| `GET /api/t3code` | Ob T3 Code an ist, was es blockiert (`sharing` oder `mesh`), der Zustand der Maschine und ob eine Festplatte aufbewahrt wird |
| `GET /api/t3code/edge` | Wie es um das T3 Code auf dem Edge steht: ob der Edge es für diese Box betreibt und wenn nicht, warum (`noEdge`, `notHosted` oder `noAnswer`), sein Zustand, Code und Anmeldeadresse und die Zahl der Agenten auf dieser Box |
| `POST /api/t3code/remove` | Löscht die aufbewahrte Festplatte; 409, wenn T3 Code an ist, die Maschine noch ausschaltet oder es keine gibt |

KI-Werkzeuge, die mit der Box verbunden sind, können `GET /api/t3code/edge`
nicht aufrufen, weil die Antwort den Anmeldecode enthält.

Jedes angemeldete Mitglied mit passendem Zugriff kann auch die virtuelle
T3-Code-Umgebung benutzen, die der Edge hostet:

| Route | Macht | Werkzeug des Begleiters | Art |
| --- | --- | --- | --- |
| `POST /api/t3code/exec` | Führt einen Befehl in der Umgebung aus | `t3code_exec` | schreibend |
| `POST /api/t3code/file/read` | Liest einen Teil einer Datei darin | `t3code_file_read` | lesend |
| `POST /api/t3code/file/write` | Schreibt eine Datei darin | `t3code_file_write` | schreibend |
| `POST /api/t3code/files` | Listet ein Verzeichnis darin auf | `t3code_files` | lesend |

Die Last wird über die genannten Boxen des Edge ausbalanciert: Jeder Aufruf
geht an die am wenigsten ausgelastete Box, außer du gibst einen Boxnamen oder
einen festen Schlüssel an. Die Route `GET /api/t3code/edge` bleibt nur für
Administratoren und wird KI-Werkzeugen nie angeboten.
