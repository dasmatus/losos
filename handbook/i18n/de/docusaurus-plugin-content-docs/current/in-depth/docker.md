---
title: Docker pro Konto
sidebar_position: 11
mdx:
  format: md
---

# Docker pro Konto

Jedes Konto auf einer Box, das Container ausführt, hat einen eigenen
Docker-Daemon. Der Daemon läuft ohne root, als Systembenutzer, der nur für ihn
angelegt wird:

| Konto | Daemon-Benutzer | Läuft, solange |
| --- | --- | --- |
| `notshared` | `docker-notshared` | auf einer Box immer, auf einem Edge nie |
| `shared` | `docker-shared` | die Box ihren Speicher in einem Mesh teilt |
| `kindashared` | `docker-kindashared` | die Box mit ihren lokalen Gateways teilt |
| das Mesh | `docker-mesh` | die Box in einem Mesh ist |

## Warum ein eigener Benutzer

Der Daemon-Benutzer ist nicht das Konto. Er hat keinen Home-Ordner, kein
Passwort und keine Login-Shell und besitzt nichts außer seinem Image-Speicher
unter `/var/lib/losos-docker/<Konto>`. Ein Container läuft als dieser Benutzer
oder als eine seiner Sub-IDs (ab 500000, 600000 und 700000), nie als root. Ein
Prozess, der aus einem Container ausbricht, läuft als ein Benutzer, der die
Dateien des Kontos nicht lesen kann.

## Nur lososd verbindet sich mit ihm

Der Socket ist `/run/losos-docker/<Konto>/docker.sock`, in einem Ordner mit
Modus 700, der dem Daemon-Benutzer gehört. Nur dieser Benutzer und root können
ihn öffnen. lososd läuft als root und ist das einzige Programm, das sich von
außen mit ihm verbindet. Auch das [Port-Plugin](#veröffentlichte-ports) der
Box nutzt ihn, es läuft im Daemon. Keine App, keine Gruppe und kein TCP-Port
erreicht einen Daemon, auch das Konto selbst nicht. Das
[App-Format](app-format.md) lehnt jede Compose-Datei ab, die den Socket oder
die Adresse einer Container-Engine nennt, also kann eine App keinen verlangen.

## Netzwerk

Ein Dienst läuft im Netz des Hosts, wie es das App-Format schon verlangt,
oder in einem Overlay-Netz eines Swarms. rootlesskit gibt dem Daemon über
pasta einen eigenen Netzwerk-Namespace, und ein Port, den ein Container dort
öffnet, wird auch auf der Box geöffnet. Eine Standard-Bridge hat rootless
Docker auf einer Box nicht. Sobald der Daemon einem Swarm beitritt, fügt
Swarm das anfügbare Overlay-Netz `losos-mesh` für den Verkehr zwischen den
Boxen hinzu, und ein Swarm kann daneben weitere Overlays haben. Wie sie ohne
root funktionieren, steht unter [Swarm](#swarm-netze-ohne-root).

## Veröffentlichte Ports

Die Firewall der Box öffnet einen Port für das LAN, solange ein Container oder
ein Swarm-Dienst ihn veröffentlicht (`docker run --network front -p 8080:80`,
`docker service create --publish 8080:80`), und schließt ihn, wenn er wegfällt. Für einen Port
muss nichts eingestellt werden. Drei Arten bleiben geschlossen:

- ein Port, der auf `127.0.0.1` veröffentlicht ist und nur für dieses Docker
  gedacht ist;
- ein Port, auf dem ein Container im Netz des Hosts lauscht, ohne ihn zu
  veröffentlichen;
- jeder Port des Mesh-Swarms auf einer Box, die einen Edge nutzt, denn dort kann
  der Betreiber des Edge entscheiden, was veröffentlicht wird. Sie bleiben auch
  zu, wenn der Tunnel später ausgeschaltet wird.

Docker ohne root darf die Firewall der Box nicht ändern, darum teilen sich zwei
Teile die Arbeit. In jedem Daemon läuft ein
[verwaltetes Docker-Plugin](https://docs.docker.com/engine/extend/),
`losos/ports`. Es liest die Liste der veröffentlichten Ports des Daemons und
meldet sie alle zwei Sekunden. Es hat keine Capabilities und ein eigenes
AppArmor-Profil. Auf der Box nimmt der Dienst `losos-docker-ports` die Meldung
an und öffnet einen Port nur, wenn der Daemon dieses Kontos und kein anderes
Programm darauf lauscht. Ein Container kann deshalb nie einen Port der Box
selbst öffnen, selbst wenn er den Daemon übernähme. Endet das Plugin oder
sein Daemon, schließen sich seine Ports.

Durch kommen nur private Adressen (`10.0.0.0/8`, `172.16.0.0/12` und
`192.168.0.0/16`) und nur über IPv4. Der Router bleibt unverändert, aus dem
Internet wird also nichts neu erreichbar. `losos.docker.openPorts = false`
schaltet das ab, und auf einem Edge selbst ist es aus. **Einstellungen →
Protokolle** zeigt mit dem Dienst **Das ganze Journal** jeden Port, wenn er sich
öffnet oder schließt.

`nix/tests/docker-ports.nix` prüft das von einem Laptop im LAN zweier Boxen aus.

## Dienste aus dem Store

Ein Dienst aus dem Bereich Store läuft auf dem Docker des Kontos, unter dem
er läuft. Der Sync des Stores macht aus jedem einen eigenen Stack,
`store-<id>`, der den Container unter `docker-<Konto>` im Netzwerk des Hosts
startet, ohne Capabilities und ohne neue Privilegien. Sein `/data` ist sein eigener Ordner in der Datendomäne des Kontos.
Das Home des Kontos bleibt für seine Gruppe und alle anderen zu: Eine
Zugriffsliste lässt `docker-<Konto>` durch es hindurch bis zu diesem Ordner,
ohne es auflisten zu dürfen, und lässt das, was der Container schreibt, für
das Konto lesbar. Add-ons laufen weiter auf Podman als
`notshared`.

PostgreSQL, Redis, MariaDB und MySQL laufen als
Datenbankbenutzer ihres eigenen Images. Die Box prüft, ob sie antworten, bevor
sie als laufend gelten, und übergibt ihnen ihr Passwort als Secret von Swarm.
Bei jedem anderen Image nutzt die Box die eigene Zustandsprüfung des Images,
falls es eine hat, und die Werte, die du eingibst, sind Einstellungen des
Dienstes. Ein Image, das als root mit zusätzlichen Rechten starten muss, etwa
`nginx`, läuft hier nicht. `backend/store-core/data/services.json` führt die
Dienste mit Image, Port, Datenordner, Benutzer und Einstellungen auf.
`nix/store-list/update.ts` schreibt die Datei aus der Liste von
awesome-selfhosted, den Rezepten daneben und den Regeln, die weglassen, was
eine LosOS-App schon macht. Ein Dienst, der seine Sitzungen signiert, bekommt
einen zufälligen Wert, der für diese Installation gemacht wird. `nix/tests/store-docker.nix` startet so einen
Dienst und eine Datenbank.

![Store mit den Systemdiensten: installiertes Jellyfin neben Home Assistant, Audiobookshelf und FreshRSS zum Installieren.](@site/docs/img/store-services-de.png)

## Stacks

Apps ([App-Format](app-format.md)) und Store-Dienste sind Stacks: Der Docker
jedes Kontos ist ein Swarm aus einer Box, auf den Loopback-Ports 2471 bis
2473, und `losos-stack` schickt ihm einen Stack pro App. Swarm startet ihn
dann nach jedem Neustart, ersetzt einen Dienst, der anhält, und bewahrt seine
Secrets und Configs auf. Ein Update, das nicht funktioniert, geht auf die
vorherige Version zurück. `losos-stack` holt zuerst die Images und wartet, bis
jeder Dienst stabil läuft, also sagt eine gescheiterte Installation, warum.

`127.0.0.1` in einer App ist der Docker ihres Kontos, nicht die Box: Apps
eines Kontos erreichen einander dort, die eigenen Dienste der Box nicht.

## KVM

Hat die Box `/dev/kvm`, startet ein Daemon seine Container standardmäßig in
KVM: crun, als `krun` aufgerufen, bootet jeden Container als eigene kleine
virtuelle Maschine (libkrun) mit den Prozessen des Containers darin. Ein
Prozess, der aus dem Container ausbricht, läuft auf dem Kernel dieser
Maschine, nicht auf dem der Box. Die Sockets der Maschine werden im
Netzwerk-Namespace des Daemons geöffnet, ein Dienst im Host-Netz antwortet
also weiter auf den Adressen der Box. Die Maschine eines Store-Dienstes
bekommt eine virtuelle CPU und höchstens 512 MiB Speicher, und die Box gibt
ihr eine Seite erst, wenn die Maschine sie benutzt.
Für jede Datei, die die Maschine benutzt, hält die Box eine offen. Das
Programm der Maschine darf deshalb so viele offen haben, wie das harte Limit
des Daemons erlaubt.

Eine Box ohne `/dev/kvm` (ein alter Prozessor oder eine virtuelle Maschine
ohne verschachtelte Virtualisierung) startet ihre Container wie bisher mit
runc, ebenso eine Box in einem Emulator wie QEMU ohne KVM, dessen `/dev/kvm`
die Maschine von libkrun nicht ausführen kann. Das KVM-Modul des Prozessors
kann kurz nach dem Daemon laden; der Daemon wartet darauf und startet einmal
neu, um es zu benutzen. `losos.docker.kvm = false` behält überall runc.
`docker info` zeigt, welche Runtime ein Daemon benutzt.

Der VMM, den libkrun startet, ist der eigene Prozess des Containers. Er behält
die Namespaces des Containers, läuft als `docker-<account>` ohne Capabilities
und ohne neue Privilegien unter dem seccomp-Filter von Docker und sieht nur
die Dateien des Containers und sein `/data`. Verschachtelte Virtualisierung
bleibt aus. Für den ganzen Daemon erlaubt seine Unit als Geräte nur `/dev/kvm`
und `/dev/net/tun`, hält `/usr`, `/boot` und `/etc` schreibgeschützt, sperrt
den Zugriff auf Kernelmodule, das Kernel-Log und die Uhr und erlaubt nur
Unix-, IP- und Netlink-Sockets.

## AppArmor

Jeder Container läuft unter einem AppArmor-Profil, das der Kernel durchsetzt,
zusätzlich zu den Namespaces und dem seccomp-Filter von Docker. Ein Container
kann es nicht abwählen, und für einen privilegierten gilt dasselbe Profil. Das
Profil verweigert:

- das Einhängen von Dateisystemen und eigene User-Namespaces;
- das Schreiben in die Einstellungen des Kernels in `/proc` und `/sys` und das
  Lesen seiner Schlüssel und Symbole;
- rohen Speicher und ganze Festplatten;
- den Socket einer Container-Engine;
- Paket-Sockets, damit ein Container den Verkehr des geteilten Netzes nicht
  mitschneiden kann;
- jede Capability außerhalb von Dockers Standardsatz sowie Signale oder Tracing
  gegenüber einem Prozess außerhalb eines Containers.

Eigene Dateien und Programme des Containers, TCP, UDP und Unix-Sockets sind
nicht eingeschränkt.

Rootless Docker kann das nicht allein, denn es darf kein Profil in den Kernel
laden. Die Box lädt die Profile beim Booten als root, und ein kleines
Programm, das vor der Container-Runtime läuft, trägt den Namen des Profils in
die Konfiguration jedes neuen Containers ein. Fehlt das Profil, startet der
Container nicht.

Es gibt zwei Profile. `losos-container` gilt für einen Container unter runc.
`losos-container-vm` gilt für den Monitor eines Containers in KVM: Die Programme
des Containers laufen in der Maschine, deshalb darf der Monitor auf der Box gar
kein Programm starten.

AppArmor ist immer an, keine Einstellung schaltet es aus.
`nix/tests/docker-apparmor.nix` prüft normale, privilegierte und Swarm-Container.

## Swarm

Docker Swarm ist das Mesh der Box und ihre einzige Schicht zur Orchestrierung
von Containern; er ersetzt Kubernetes, k3s, rke2, kubectl und Helm. Er läuft
in einem eigenen Daemon, `docker-mesh`, getrennt vom `docker-notshared` des
Besitzers, damit die Aufgaben des Mesh nie im Konto des Besitzers laufen.
Derselbe
Daemon kann Swarm-Manager oder -Worker sein. Die Rolle wird erst zur Laufzeit
gewählt, also startet jede Box dasselbe Image. Swarm lauscht auf allen Adressen
im Namespace und gibt die LAN-Adresse der Box bekannt, sodass Port 2377 den
Manager wie jeder andere Container-Port erreicht.

Ältere Versionen ließen den Swarm des Mesh in `docker-notshared` laufen. Eine
aktualisierte Box verschiebt ihn einmal nach `docker-mesh`: Die Box bleibt
beigetreten, und ein Edge behält seine Dienste und Beitritts-Tokens. Images
werden neu geladen. Eine Box, die das Mesh inzwischen verlassen hat, benennt
den Ordner mit dem alten Zustand in `swarm.old` um, damit die Apps des
Besitzers einen eigenen Swarm bekommen.

Swarm enthält:

- ein **eingebautes Routing-Mesh** im Ingress-Overlay, sodass ein
  veröffentlichter Port eines Dienstes auf jeder Box des Swarms antwortet;
- einen **eingebauten Lastverteiler** (eine virtuelle IP und interne
  DNS-Dienstsuche), der Anfragen auf die gesunden Replikate eines Dienstes
  verteilt;
- Replikation von Diensten, Platzierungsregeln, Secrets und Configs;
- ein **verschlüsseltes, anfügbares Overlay-Netz**, `losos-mesh`, das bei
  `docker swarm init` entsteht. Kopien von [Volumes](docker-volumes.md) laufen
  stattdessen über die eigenen Verbindungen von [Hivemind](hivemind.md).

Swarm verwendet die Ports 2377/tcp (Manager) sowie 7946/tcp und 7946/udp
(Gossip). Der Overlay-Verkehr zwischen den Boxen läuft über 4790/udp, und auf
4790/tcp schicken sich die Boxen gegenseitig ihren öffentlichen Schlüssel.
Eine Box außerhalb des Mesh startet `docker-mesh` und öffnet diese Ports erst,
wenn sie einen Swarm startet oder einem beitritt. Die Ports, die ein Dienst
veröffentlicht, öffnet die Firewall der Box von selbst
([Veröffentlichte Ports](#veröffentlichte-ports)).

### Der Schalter zum Teilen {#sharing-switch}

**Mit den Edge-Gateways dieses Netzwerks teilen** im Bereich Mesh
(`losos.sharingLocally`) schaltet [Hivemind](hivemind.md) und die Teilnahme der
Box an einem Swarm zusammen ein und aus. Welcher Swarm das ist, hängt vom
Netzwerk ab:

| Im Netzwerk der Box | Manager | Die Box |
| --- | --- | --- |
| ein Edge-Gateway | das Gateway | tritt als Worker bei, höchstens eine Minute nachdem sie es gefunden hat |
| kein Gateway | die Boxen, höchstens drei davon | bildet einen Swarm mit den Boxen, mit denen sie [gekoppelt](hivemind.md#koppeln) ist |

Ein Gateway gibt sein Worker-Token nur Boxen des eigenen Netzwerks, unter
`POST /cluster/lan`. Die Box fragt jede Minute neu und folgt so einem Gateway,
das eine neue Adresse oder einen neuen Swarm hat.
`losos.edgeGateway.cluster.openJoin` schaltet das ein, und im
[Gateway-Image](edge-federation.md) ist es an. Boxen eines Gateways [halten auch
Kopien der Volumes der anderen](docker-volumes.md#same-gateway), über
`POST /cluster/pool`.

Ein Manager entscheidet, was läuft. Wer in deinem Netzwerk ein Gateway
betreibt, kann also in `docker-mesh` jeder Box, die mit ihm teilt, Container
starten. Sie laufen getrennt vom Konto und den Daten des Besitzers.

Taucht ein Gateway in einem Netzwerk auf, dessen Boxen schon einen eigenen Swarm
haben, wechselt eine Box, die allein in einem leeren Swarm ist, in den des
Gateways. Ein Swarm mit einer zweiten Box oder einem Dienst bleibt, wie er ist.

Den Schalter auszuschalten löscht nichts:

- Die Box wird geleert, gibt ihre Rolle als Manager ab und verlässt den Swarm.
  Die anderen Boxen führen die Dienste weiter.
- Bleibt kein anderer Manager übrig, wird der Swarm mit seinen Diensten und
  Geheimnissen auf der Box beiseitegelegt. Er kommt zurück, wenn der Schalter
  wieder an ist.
- Hivemind hört auf. Seine Kopien von [Volumes](docker-volumes.md) bleiben auf
  der Festplatte. Ein Volume läuft ohne diese Box weiter, solange die Mehrheit
  seiner Kopien auf den anderen liegt; sonst wartet es, bis die Box wieder teilt.

Eine Box im Mesh einer weiter entfernten Edge (`losos.cluster.enable` mit dem
Tunnel) holt ihr Worker-Join-Token vom Registrar dieser Edge und tritt dem unter
`losos.cluster.serverAddr` genannten Manager über `losos-mesh-join` bei.

Die Abfrage `swarmStatus` der API meldet Zustand und Knoten. Die Mutationen
`swarmStart`, `swarmJoin` und `swarmLeave` sind für eine Box, die nichts teilt.

`nix/tests/kindashared.nix` startet ein Gateway und eine Box: der Schalter ohne
Gateway, das Gateway übernimmt, seine Adresse ändert sich, und der Schalter geht
aus. `nix/tests/sharing-toggle.nix` macht dasselbe mit zwei Boxen ohne Gateway.

`nix/tests/docker-accounts.nix` startet zwei Boxen. Es prüft, welche Daemons
laufen, wem sie gehören und wer ihre Sockets öffnen kann. Dann verbindet es die
beiden `notshared`-Daemons zu einem Swarm und startet einen Dienst, der auf
beiden Boxen antwortet.

### Swarm-Netze ohne root

Der Kernel erlaubt einem rootless Docker weniger, als ein Swarm braucht. Die
Box nutzt deshalb zwei andere Mechanismen.

**Lastverteilung.** Docker verteilt Anfragen sonst mit IPVS, das nur root der
Box einrichten darf. Die Daemons hier nutzen stattdessen nftables
(`--firewall-backend=nftables`), das in ihren eigenen Namespaces funktioniert.
Eine Anfrage an die Adresse eines Dienstes oder an seinen veröffentlichten
Port auf irgendeiner Box des Swarms geht an einen zufällig gewählten Task.
Starten oder stoppen Tasks, ändert Docker die Regeln sofort.

**Der Weg zwischen den Boxen.** Jede Box erzeugt einen WireGuard-Schlüssel und
bewahrt ihn bei ihren anderen [Zugangsdaten](../reference/credentials.md) auf.
`losos-swarm-link` legt das Gerät auf der Box an und verschiebt es in den
Namespace des Daemons, der im Mesh ist. Der Verkehr aller Overlays läuft
verschlüsselt hindurch. Die Schlüssel der anderen Boxen findet das Plugin
`swarmnet` von lososd, und `losos-swarm-net@mesh` setzt sie aus den Namespaces
des Daemons heraus am Gerät. Die Adresse einer Box ist dort der Anfang des
SHA-256 ihres öffentlichen Schlüssels. Swarm nennt seinen Mitgliedern die
Adressen der anderen, also entspricht ein fremder Schlüssel keiner davon und
wird abgelehnt. Ein Netz mit `--opt encrypted` funktioniert auch, und
verschlüsselt wird es von WireGuard. Ein Paket für so ein Netz, das nicht
durch das Gerät kam, verwirft Docker weiterhin.

Namen brauchen nichts weiter: `web` ist die Adresse eines Dienstes, und
`tasks.web` sind die Adressen seiner Tasks, auf jeder Box mit einem Container
in diesem Netz.

Die Abfrage `swarmNetworks` der API zeigt, was das Plugin gefunden hat: die
Overlay-Netze jedes Daemons, die Boxen in jedem davon, die Boxen, die der
verschlüsselte Weg erreicht, und die, auf die er noch wartet.

`nix/tests/swarm-net.nix` startet drei Boxen und prüft das alles von einer Box
aus, auf der kein Task des Dienstes läuft: die Namen, beide Tasks auf dem
veröffentlichten Port jeder Box, nichts Lesbares im Netzwerkverkehr, einen neu
gestarteten Daemon und eine ausgeschaltete Box.

Ein [Edge](../types/official-edge.md), der einen Swarm verwaltet, führt kein
lososd aus und hat keinen verschlüsselten Weg: Overlays reichen von Box zu Box,
nicht bis zum Edge selbst.

### Beitritt über Hivemind

Ohne Gateway im Netzwerk bildet eine Box, die teilt, ihren Swarm selbst, mit den
Boxen, mit denen sie über [Hivemind](hivemind.md) gekoppelt ist, ohne Edge und
ohne eingetippten Token. Das tut auch eine Box im Mesh, die dessen Konfiguration
führt ([Autoprovision](autoprovision.md)). Alle 20 Sekunden schreibt lososd das
Angebot der Box in einen eigenen Hivemind-Ordner: in welchem Swarm sie ist, seine
Manager und, bei einem Manager, die Beitritts-Token. Das Angebot ist mit dem
Mesh-Schlüssel der Box signiert, und eine Box nimmt nur Angebote an, die in den
letzten drei Minuten signiert wurden, und zwar mit dem Schlüssel, den die
gekoppelte Box selbst über die gekoppelte Verbindung als ihren genannt hat, oder
mit einem aus `losos.autoprovision.trustedKeys`. Eine Box in keinem Swarm tritt
dem Swarm der Box mit dem niedrigsten Namen bei: als Manager, bis drei Manager
bereit sind, danach als Worker. Wird kein Swarm angeboten, startet die Box mit
dem niedrigsten Namen einen. Boxen, die jede einen eigenen Swarm gestartet haben,
bevor sie das Angebot der anderen erhalten haben, sind am Ende in einem: Eine
Box allein in einem Swarm ohne Dienste verlässt ihn und tritt dem größeren
Swarm bei, bei gleicher Größe dem der Box mit dem niedrigsten Namen. Einen
Swarm mit einer zweiten Box oder einem Dienst verlässt eine Box so nie.
Manager entfernen auch den unbenutzten Eintrag, den eine Box hinterlässt, wenn
ihr Beitritt auf halbem Weg scheitert, damit er nie gegen das Quorum der
Manager zählt. Sind weniger als drei Manager übrig, befördert ihr Leader den
Worker mit dem niedrigsten Namen, dessen Box seinen Knoten angeboten hat,
damit der Swarm wieder drei hat. Ein Manager, der nur ausgeschaltet ist, zählt
weiter mit.

`nix/tests/swarm-hivemind.nix` startet drei Boxen, die sich über Hivemind
koppeln und selbst einen Swarm mit drei Managern bilden. Danach läuft ein
Dienst auf allen dreien, und eine Box wird ausgeschaltet, während der Swarm
ihre Aufgabe auf eine eingeschaltete Box verschiebt. Dieser Dienst speichert
keine Daten. Ein Dienst, der welche hat, kann sie auf [ein Volume mit Kopien
auf mehreren Boxen](docker-volumes.md) legen.

Ein [Job](../manual/jobs) ist ein Dienst, der einmal auf einer Box läuft.
lososd startet ihn, liest seine Ausgabe und entfernt ihn.

### Labels, Leeren und das Rechenfenster

Das Angebot einer Box nennt auch ihren Swarm-Knoten und drei Labels:
`losos.box` (ihr Name), `losos.kvm` (ob ihre Container in einem KVM-Gast
starten) und `losos.sharing` (ob sie ihren Speicher teilt). Nur ein Manager
kann einen Knoten ändern, also setzt jeder Manager die Labels jeder Box nach
ihrem Angebot, und ein Stack kann einen Dienst mit einer Bedingung wie
`node.labels.losos.sharing == true` platzieren. Das Angebot einer Box gilt nur
für den Knoten, dessen eigenes Docker den Namen dieser Box hat, also kann
keine Box eine andere leeren oder umbenennen. Alle anderen Labels bleiben, wie
sie sind.

Bevor eine Box herunterfährt, zum nächtlichen Neustart oder zum Löschen,
wird sie geleert. Die Unit `losos-swarm-drain` wartet beim Herunterfahren:
Sie bittet lososd, das Angebot der Box als leerend zu markieren, ein Manager
setzt den Knoten auf `drain`, und der Swarm verschiebt ihre Aufgaben auf
andere Boxen. Sobald auf der Box keine Aufgabe mehr läuft, meldet lososd das,
und das Herunterfahren geht weiter, nach höchstens zwei Minuten. Ist die Box
zurück, verlangt ihr Angebot wieder `active`.

Auf einem Edge mit eingeschaltetem Mesh hält `losos-mesh-window` das
Rechenfenster jeder Box ein: Jede Minute liest es die Fenster, die die Boxen
geschickt haben, und versieht den Knoten jeder Box innerhalb ihres Fensters
mit `losos.window=open`, solange ihr Besitzer Rechenleistung teilt und weg
ist, sonst mit `losos.window=closed`. Arbeit, die nur im Fenster laufen darf,
wird mit `node.labels.losos.window == open` platziert, und der Swarm stoppt
sie, wenn das Label auf `closed` wechselt. Ein Dienst, der für 24 Stunden am
Tag bezahlt wird, etwa eine gemietete Maschine, hat keine solche Bedingung und
läuft weiter. Das Fenster wird in der Zeitzone der Box gelesen, und ein
Fenster, das sich nicht lesen lässt, bedeutet `closed`. Der Edge findet den
Knoten einer Box über das Engine-Label `losos.node`, das `docker-mesh` auf den
Mesh-Knotennamen der Box setzt. lososd behält jedes Label, das es nicht selbst
setzt, also hebt eine Box das Label des Edge nie auf. Eine Box im Swarm eines
Edge wird nicht geleert: Das kann nur ein Manager, und das ist der Edge.

`nix/tests/swarm-hivemind.nix` prüft die Labels und das Leeren auf seinen
drei Boxen.

### Im Ruhezustand gesperrt

Ein Swarm-Manager hat den ganzen Swarm auf der Platte: jeden Dienst, jedes
Geheimnis und die Stelle, die die Zertifikate der Knoten signiert. Der Swarm
des Mesh nutzt Dockers Autolock. Damit ist diese Kopie verschlüsselt, und ein
Daemon, der neu startet, bleibt `locked`, bis er den Schlüssel bekommt.

Den Schlüssel erzeugt Docker. lososd schaltet Autolock in jedem Swarm ein, den
diese Box verwaltet, und versiegelt den Schlüssel als Zugangsdatum
`swarm-unlock-key` ([Zugangsdaten](../reference/credentials.md)), an das TPM,
wenn die Box eines hat. Nach einem Neustart, einem Absturz oder einem Update
gibt es ihn dem Daemon innerhalb weniger Sekunden. Lässt sich der Schlüssel
nicht versiegeln, geht Autolock wieder aus, ein Swarm ist also nie mit einem
Schlüssel gesperrt, der nirgends gespeichert ist. Alle Manager eines Swarms
teilen sich einen Schlüssel, und jeder versiegelt seine eigene Kopie. Ein
Worker hat keine Kopie des Swarms und damit nichts zu sperren. Ein Edge, der
einen Swarm verwaltet, macht dasselbe ohne lososd, in `losos-mesh-swarm`.

Ein beförderter Worker wird erst Manager, wenn die anderen seinen Port 2377
erreichen. Gelingt das nicht, hält Docker seinen Swarm an, und ein gesperrter
startet nicht von selbst wieder. lososd startet den Daemon dann neu, bis die
Box beigetreten ist. Es versucht es sofort noch einmal und wartet dann jedes
Mal länger, höchstens zehn Minuten.

Ist der Schlüssel verloren, etwa weil das TPM gelöscht wurde, kann nichts die
Kopie dieser Box wieder öffnen. Dasselbe gilt, wenn beim ersten Sperren eines
Swarms der Strom ausfällt, nachdem Docker den Schlüssel erzeugt und bevor
lososd ihn versiegelt hat. Bietet eine gekoppelte Box einen Swarm an, verwirft
die Box ihre gesperrte Kopie und tritt als neuer Knoten wieder bei. Eine Box,
die allein ist, bleibt gesperrt, und **Einstellungen → Mesh → Docker Swarm** sagt
das. Für einen neuen Swarm schaltest du den Schalter zum Teilen aus, wendest an
und schaltest ihn wieder ein; die Dienste des alten sind dann weg. Auch bei
einem Edge in diesem Zustand muss der Betreiber einen neuen Swarm starten.

Die Swarms aus einer Box, in denen die Apps und die Dienste aus dem Store
laufen ([Stacks](#stacks)), sind nicht so gesperrt. Sie liegen wie alles andere
auf dem verschlüsselten Volume der Box.

`nix/tests/swarm-lock.nix` prüft, dass der Schlüssel in keiner Datei auf der
Platte steht, dass der Daemon ohne lososd gesperrt bleibt und dass der Swarm
und sein Dienst nach einem Neustart des Daemons, einem Absturz und einem
Neustart der Box wieder da sind.

## Grenzen

Jeder Daemon-Benutzer hat ab dem Start einen systemd-Benutzermanager, und
Docker bittet ihn um einen Scope pro Container (cgroup-Treiber `systemd`). Der
Scope setzt die eigenen Speicher-, CPU- und Prozesslimits des Containers.
`docker service create --limit-memory 64m --limit-cpu 0.25 --limit-pids 40`
begrenzt also jeden Task: Wer seinen Speicher überschreitet, wird beendet, und
wer einen ganzen Kern zu nutzen versucht, bekommt ein Viertel davon. Ein
Container ohne Limits kann nutzen, was die Box hat. `cpuset`-Limits (Bindung
an Kerne) gibt es nicht.

Der Benutzermanager läuft unter derselben Geräterichtlinie und Sandbox wie der
Daemon. Wird ein Daemon mit `kill` beendet, enden seine Container mit ihm.

`nix/tests/docker-limits.nix` startet Swarm-Tasks, die jedes Limit zu
überschreiten versuchen.
