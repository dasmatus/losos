---
title: Mesh
sidebar_position: 3
mdx:
  format: md
---

# Mesh

![Der Bereich Mesh auf einer Box ohne erreichbaren Edge-Gateway.](@site/docs/img/mesh-none-de.png)

Eine Box kann freien Speicherplatz und CPU an andere LosOS-Boxen verleihen.
Der Beitritt ist standardmäßig aus. Der Bereich Mesh hat zwei Schalter: dem
Mesh beitreten und Rechenleistung teilen. Der dritte Schalter, das Teilen der
Festplatte dieser Box, liegt im Bereich [Markt](/in-depth/market.md), weil Speicher zu
verleihen und dafür bezahlt zu werden eine einzige Entscheidung ist. Der
Schalter funktioniert, ob die Edge dieser Box den Marktplatz anbietet oder
nicht.

Auf einer Box, die einem [Edge-Gateway](/in-depth/edge-web-ui.md) beigetreten ist,
liegen diese Schalter auf dem Gateway, je einer für alle seine Boxen. Der Bereich
Mesh zeigt dann drei Schritte: mit dem Gateway verbunden, dem Mesh beitreten und
die Box verleihen, während du schläfst. Der nächste Schritt hat eine
Schaltfläche, die seinen Schalter auf dem Gateway öffnet. Der Rest des Bereichs
steht unter **Details**.

## Docker-Swarm-Mesh {#docker-swarm-mesh}

Jede Box betreibt rootless Docker pro Konto (`notshared`, `shared`,
`kindashared`) und nutzt **Docker Swarm** als ihr einziges Mesh und ihre
einzige Schicht zur Container-Orchestrierung; es ersetzt Kubernetes, k3s,
rke2, kubectl, Helm und KubeVirt. Die eigenen Apps der Box laufen auf ihren
lokalen rootless Daemons; das Mesh ist die Swarm-Schicht, der Boxen beitreten,
um Speicher und Rechenleistung zu teilen.

Docker Swarm bringt die Infrastruktur des Mesh selbst mit, ohne separate
Kubernetes-Control-Plane:

|                     | Docker-Swarm-Mesh                                         |
| ------------------- | --------------------------------------------------------- |
| Routing             | eingebautes Routing-Mesh im Ingress-Overlay               |
| Auffinden & Lastverteilung | eingebauter Lastverteiler und interne DNS-Dienstsuche |
| Transport           | verschlüsseltes, anfügbares Overlay-Netz `losos-mesh`     |
| Speicher            | Volumes des Treibers `losos`, mit Kopien auf gekoppelten Boxen |
| Ports               | 2377/tcp (Manager), 7946/tcp+udp (Gossip), 4790/udp (Overlays), 4790/tcp (öffentlicher Schlüssel) |

:::warning[Halte deine eigenen Dienste aus dem Mesh heraus]
Deine eigenen Apps laufen auf den rootless Docker-Daemons der Box, nicht im
Mesh. Die Box startet jede Nacht um 00:07 neu, und ein Mesh-Ausfall darf deine
eigenen Dienste niemals offline nehmen. Halte sie getrennt.
:::

Eine Box ist in einem Swarm, solange sie teilt, und niemand startet einen von
Hand oder tritt ihm von Hand bei. **Mit den Edge-Gateways dieses Netzwerks
teilen** im Bereich Mesh bringt sie in den Swarm des Gateways in ihrem Netzwerk
oder in einen, den die gekoppelten Boxen selbst verwalten ([Der Schalter zum
Teilen](docker.md#sharing-switch)). Eine Box im Mesh einer weiter entfernten Edge
holt ihr Worker-Join-Token vom Registrar dieser Edge und tritt dem Manager unter
`losos.cluster.serverAddr` über `losos-mesh-join` bei.

## Rechenleistung teilen {#sharing-compute}

Die Box nimmt Mesh-Arbeit nur an, wenn beides zutrifft:

1. Die aktuelle Uhrzeit liegt innerhalb des Fensters, das du festgelegt
   hast (`losos.cluster.computeWindow`).
2. Die Box ist im Leerlauf (`losos.cluster.idleLoadThreshold`).

Leerlauf kann das Fenster früher schließen. Außerhalb des Fensters kann er es
nicht öffnen.

:::note[Unbekanntes gilt als beschäftigt]
Alles Unbekannte gilt als beschäftigt: keine Leerlaufmeldung, eine veraltete
Meldung oder eine Edge, die gerade neu gestartet ist. Die Edge wertet das
Fenster in der Zeitzone der Appliance aus.
:::

## Das Edge-Gateway finden {#finding-the-edge}

Edge-geführtes Teilen braucht eine erreichbare Edge. Das Docker-Swarm-Mesh im
LAN funktioniert auch ohne (siehe oben), aber eine Box ohne erreichbare Edge
kann Registrar und Markt der Edge nicht nutzen, egal wie ihre Schalter stehen,
deshalb sucht `lososd` alle 20 Sekunden nach einer:

- **im lokalen Netzwerk**, per DNS-SD, ohne Konfiguration. Eine Edge mit
  `losos.edgeGateway.lan.advertise = true` veröffentlicht `_losos-edge._tcp` über
  mDNS mit einem `url=`-Eintrag, der ihre Registrar-API nennt, und die Box
  findet sie über systemd-resolved. Das ist der Standard.
- **unter einer Adresse, die du setzt**, `losos.edgeGateway.registrarUrl`, nur
  als freiwillige Vorgabe, wenn die Edge nicht in diesem LAN ist. Standardmäßig
  leer; einen Standard-Host gibt es nicht. Die Box prüft sie, ob der Tunnel
  eingeschaltet ist oder nicht.

Ein Kandidat zählt erst, wenn sein `/health` antwortet. Mehrere können
gleichzeitig erreichbar sein, etwa die Edge einer Firma im LAN und die
öffentliche über das Internet. `GET /api/edge` listet sie alle auf, LAN zuerst,
und der Bereich Mesh zeigt sie als Liste: das verbundene Edge-Gateway oben mit
Häkchen, darunter **Verfügbar in diesem Netzwerk** für die übrigen, oder "Suche
nach Edge-Gateways…" samt dem, wann zuletzt gesucht wurde. Die Liste ändert
sich, wenn Gateways erscheinen oder verschwinden. Eine Box kann auch ein
Gateway nutzen, das sie nur gefunden hat. **Verbinden** in dessen Zeile tritt
ihm bei, und von da an legt das Gateway die Optionen der Box fest. Teilen ist erlaubt, solange
irgendeine davon antwortet. Die eigene Festplatte einer Box zu vergrößern
braucht überhaupt keine Edge, ein LAN-Swarm auch nicht. Eine Edge braucht es
weiterhin für den Internet-Tunnel und edge-geführtes Teilen. In einem LAN ohne
Internet ist diese Edge ein ständig eingeschalteter PC mit dem Edge-Modul,
siehe [Edge-Gateway, Edge im selben
LAN](/in-depth/master-proxy.md#edge-on-the-same-lan).

![Der Bereich Mesh sucht nach Edge-Gateways.](@site/docs/img/mesh-searching-de.png)

![Der Bereich Mesh mit einem verbundenen Edge-Gateway und weiteren in diesem Netzwerk.](@site/docs/img/mesh-list-de.png)

Solange keine Edge antwortet, kann die Box trotzdem mit ihrem eigenen Netzwerk
teilen, wo die gekoppelten Boxen den Swarm verwalten. Nur
`losos.sharingMyStorage` wird mit 409 und dem
Grund beantwortet, und dieser Schalter ist mit demselben Satz ausgegraut.
Teilen auszuschalten ist immer erlaubt, und alles andere lässt sich auch
während eines Ausfalls ändern. Deine eigenen Dateien und Apps hängen nie von
der Edge ab.

Eine Box, die ihren Speicher teilt und dann zehn Minuten lang keine Edge
findet, schaltet das Teilen selbst aus, so wie es ihr Schalter täte, und der
Bereich Mesh zeigt **Teilen pausiert**. Sobald eine Edge eine Minute lang
antwortet, schaltet die Box das Teilen wieder ein. Sie nimmt nur ihre eigene
Pause zurück: Schaltest du das Teilen in der Zwischenzeit ein oder aus,
bleibt deine Wahl. `losos.edgeGateway.pauseSharingAfter` legt die Wartezeit in
Sekunden fest, `0` schaltet die Pause ab.

Für das Teilen und für den Handel prüft die Box Verschiedenes. Für das Teilen
genügt jede Edge, die antwortet. Handel auf dem Market ist nur über eine **offizielle**
Edge erlaubt, ein Gateway, das die Prüfung der Box besteht: den Pass, den sein
Betreiber signiert hat, ein TPM, das zeigt, dass ein veröffentlichtes
LosOS-Edge-Gateway-Image unverändert gestartet ist, und die Gebührenadressen
von LosOS. Die Box prüft das bei jedem Scan. Die Zeile jeder Edge hat neben
ihrem Namen ein Zeichen, einen Haken für ein geprüftes Edge-Gateway und eine
Warnung für jede andere Edge. Der Tooltip der Warnung listet auf, was diese
Edge für diese Box nicht tun kann: auf dem Market kaufen sowie den freien
Speicher und die Rechenleistung dieser Box verkaufen. Die eigene Edge einer
Firma hat die Warnung, und das ist kein Fehler. Siehe [Edge-Gateway, offizielle
Edges](/in-depth/master-proxy.md#official-edges).

:::note[Auf virtuellen Maschinen ausprobieren]
`nix/demo/edge-lan/run.ts` bootet zwei Boxen und eine Edge in einem virtuellen
Netzwerk und testet genau das in der Reihenfolge der Prüfliste
(`nix/demo/edge-lan/CHECKLIST.md`). Zuerst ganz ohne Edge: nichts gefunden,
Teilen abgelehnt, lokale Nutzung funktioniert weiter, ein Neustart ändert
nichts. Dann mit eingeschalteter Edge: auf beiden Boxen innerhalb eines Scans
gefunden, erlaubt, Edge weg, abgelehnt, wieder da. `bun
nix/demo/edge-lan/record-driver.ts` zeichnet denselben Durchlauf aus der
Admin-Oberfläche der Boxen auf.
:::

## Speicher teilen {#sharing-storage}

Beigesteuerter Speicher liegt im Home-Verzeichnis des Benutzers `shared`
unter einer fscrypt-Richtlinie. Der Schlüssel ist im TPM versiegelt. Wenn das
Teilen aus ist, ist der Schlüssel nicht geladen und das Verzeichnis
unlesbar, selbst für root auf der laufenden Box. LUKS schützt die Box, wenn
sie aus ist; fscrypt schützt dieses Verzeichnis, wenn sie läuft.

Beigesteuerte Dateien sind pro Maschine in eigenen Namespaces abgelegt.

Auf dem Markt verkaufter Speicher ist ein Docker-Volume auf der Box des
Verkäufers selbst. Der [Volume-Treiber `losos`](/in-depth/docker-volumes.md)
legt es an, so groß wie gekauft. Es liegt unter
`/var/lib/losos-hivemind/volumes`, nicht im Home-Verzeichnis von `shared`, und
wird deshalb beim Ausschalten des Teilens nicht gesperrt. Derselbe Treiber
hält das Volume eines Dienstes auf Wunsch in mehreren Kopien auf gekoppelten
Boxen. Die Platte der Box ist verschlüsselt, aber ihr Schlüssel liegt auf
dieser Box, also kann ein Verleiher lesen, was dort gespeichert ist. Backups
eines Käufers auf so einem Volume werden deshalb zuerst auf der Box des
Käufers verschlüsselt, mit restic und dem Wiederherstellungscode des Käufers
([Marktplatz](/in-depth/market.md)).

## Verkaufen {#selling}

Speicher und Rechenleistung lassen sich über den optionalen Marktplatz auch an
andere Boxen verkaufen, in der Seitenleiste unter Mesh, Markt. Käufer zahlen
in USDC oder, wo die Edge das annimmt, in Bitcoin, Monero oder Zcash. Eine Box
zeigt den Marktplatz nur, wenn eine offizielle LosOS-Edge erreichbar ist.
Siehe [Marktplatz](/in-depth/market.md).

## Persistenz {#persistence}

Docker Swarm hält seinen Knotenzustand im State-Verzeichnis des Daemons unter
`/var/lib/losos-docker/notshared`, und das Worker-Join-Token liegt unter
`/var/secrets/losos-mesh-token`. `/var` steht auf der Persistenzliste, sodass
die Box über Neustarts hinweg Swarm-Mitglied bleibt; ohne sie wäre die Box nach
dem nächsten Neustart kein Mitglied mehr.
