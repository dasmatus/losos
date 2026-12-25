---
title: LosOS ohne Edge
sidebar_position: 4
mdx:
  format: md
---

# LosOS ohne Edge

Eine edgelose Box betreibt LosOS ganz ohne Edge: kein Tunnel zu einer Edge,
kein Edge-Registrar und kein Tang-Server der Edge, der den Festplattenschlüssel
hält. Sie ist die Rückfalllösung für ein Mesh, das funktionieren muss, bevor
die Edge fertig ist. Alles, was die Box selbst erledigt, funktioniert weiter,
Boxen im selben Netz finden und erreichen einander weiterhin, und sie können
im LAN ein Docker-Swarm-Mesh starten oder ihm beitreten.

![Die Mesh-Seite auf einer Box ohne Edge-Gateway mit dem Hinweis, dass die Box ohne Edge-Gateway, Tunnel und Mesh-Cluster läuft, und ausgegrauten Netzwerk- und Mesh-Schaltern.](@site/docs/img/mesh-edgeless-de.png)

![Der Bereich Mesh auf teambox, einer Box ohne Edge: kein Edge, die Mesh-Schalter, die einen brauchen, sind aus.](@site/docs/img/mesh-edgeless-de.png)

## Was funktioniert und was nicht

| | Edgelose Box |
| --- | --- |
| Eigene Dateien, Apps, LosOS Cloud, LosOS Repos, Chat und Anrufe im LAN | funktioniert |
| Dateien teilen und gemeinsam bearbeiten mit Leuten auf anderen Boxen im eigenen Netz | funktioniert, über `<name>.local` |
| Entsperren der Festplatte beim Start | funktioniert: TPM2, TPM2 und ein eigener Tang-Server, oder die Schlüsseldatei |
| Ein Docker-Swarm-Mesh im LAN starten oder ihm beitreten (Routing-Mesh, verschlüsseltes Overlay `losos-mesh`, Hivemind-Speicherpool) | funktioniert: Einstellungen → Mesh → Docker Swarm oder [die API der Box](../reference/api.md) |
| Die Box über eine Edge im Internet veröffentlichen (der Tunnel) | nicht verfügbar |
| Edge-geführtes Teilen, gemeinsamer Speicher über eine Edge und der Market | nicht verfügbar: dafür braucht es eine Edge |
| Die Festplatte an einen Tang-Server der Edge binden (`--tang-edge`) | abgelehnt |

## Wie Boxen einander ohne Edge finden

Jede Box veröffentlicht ihren Namen, `<hostName>.local`, und den Dienst
`_losos._tcp` per mDNS auf jeder ihrer Netzwerkschnittstellen. Auf einer
edgelosen Box ist mDNS immer an, sodass eine Box im selben Netz immer über
ihren Namen gefunden werden kann. Boxen erreichen einander unter
`https://<name>.local/mesh/v1/link`. Jede Box hat einen eigenen Schlüssel:
Bei der ersten Verbindung speichert jede den Schlüssel der anderen und weist
danach eine Box ab, die unter demselben Namen mit einem anderen Schlüssel
kommt. Das ist dieselbe Verbindung, die LosOS Cloud mit einer Edge nutzt,
also funktionieren Dateifreigabe und gemeinsames Bearbeiten genauso. Auf
einer edgelosen Box ist sie standardmäßig an (`losos.cloud.mesh.enable`).

![Mit dir geteilt, für Eva auf labbox: Booth plan.md von juraj@teambox.local, über das LAN ohne Edge geteilt.](@site/docs/img/edgeless-shared-de.png)

## Der Schalter

Eine Option schaltet die Edge ab: `losos.edgeless`. Sie ist standardmäßig
aus. Eingeschaltet lässt sie alles ausgeschaltet, was nur eine Edge leisten
kann, egal was die anderen Einstellungen sagen:
`losos.edgeGateway.tunnel.enable`, `losos.sharingMyStorage`,
`losos.sharingLocally` und `losos.inference.lend.enable`. Das Docker-Swarm-Mesh
wird nicht ausgeschaltet: Eine Box kann im LAN weiterhin einen Swarm starten
oder ihm beitreten. Eine Konfiguration, die die Festplatte an einen Tang-Server
der Edge bindet, wird schon beim Auswerten abgelehnt, nicht erst beim ersten
Start, der die Edge nicht erreicht.

`lososd` bekommt diese Einstellung als `LOSOS_EDGELESS=1`. Es prüft dann keinen
Registrar und sucht im Netz nach keiner Edge, `GET /api/edge` meldet
`edgeless: true`, und das Einschalten einer Einstellung, die nur eine Edge
leisten kann, wird mit einem Satz abgelehnt, der den Grund nennt. Das Starten
oder Beitreten eines Swarm über **Einstellungen → Mesh → Docker Swarm** oder
[die API der Box](../reference/api.md) funktioniert weiterhin.

## Bauen

Zwei Flake-Ausgaben:

```console
nix build .#nixosConfigurations.iso-edgeless.config.system.build.isoImage
nix build .#nixosConfigurations.install-edgeless.config.system.build.toplevel
```

Die erste ist der edgelose Installationsstick mit der Bezeichnung
`LOSOS_EDGELESS`. Seine Installation läuft mit `--edgeless`, sodass die
installierte Box `losos.edgeless = true;` in `modules/install-target.nix` hat
und jeder spätere Neuaufbau der Box das
behält. `--edgeless` kannst du `losos-install` auch selbst auf jedem
Installationsstick mitgeben. Es lässt sich nicht mit `--tang-edge`
kombinieren.

Die zweite ist die Box selbst, um eine Konfiguration zu prüfen oder eine
Demo zu bauen. Die Neuaufbauten auf einer Box laufen über `#install`;
edgelos macht sie die Zeile in `install-target.nix`.

## Prüfen

`nix build .#checks.x86_64-linux.losos-edgeless-eval` wertet beide edgelosen
Ausgaben aus und prüft, dass nichts eingeschaltet ist, was eine Edge
leistet, dass die Verbindung zwischen Boxen und mDNS an sind, dass die
normale Box unverändert ist und dass ein Tang-Schlüssel der Edge abgelehnt
wird.

Für den Laufzeittest mit zwei Boxen führe Folgendes aus:

```console
nix build .#checks.x86_64-linux.losos-edgeless-mesh
```

Er startet zwei vollständige edgelose Boxen, findet jede über echtes mDNS,
richtet ihre Besitzer ein, überträgt und nimmt eine Datei an, prüft die
gegenseitigen Schlüssel-Pins und verifiziert, dass ein geänderter
Box-Schlüssel in beiden Handshake-Richtungen abgelehnt wird, ohne die alten
Pins zu ersetzen oder neue Freigaben zuzustellen.

## Demo für Präsentationen

Derselbe vollständige Ablauf mit zwei Boxen lässt sich mit Bun und Nix im
Browser zeigen:

```console
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/edgeless/bootstrap.ts | bun run - --edge none
```

Füge `--pause` nach dem letzten `-` hinzu, um bei jedem Schritt auf die
Eingabetaste zu warten. Die Demo leitet die beiden Boxen an
`https://127.0.0.1:18081/` und `https://127.0.0.1:18082/` weiter und
schreibt ihre temporären Zugangsdaten sowie Hinweise für die Präsentation.
Mit `--host-mdns` kommt der Host optional in VLAN 77, damit er `boxa.local`
und `boxb.local` öffnen kann. Nur das Anlegen dieses Taps benötigt Root.
Der normale Flake-Check öffnet keine Host-Ports.

Die erzeugte Datei `~/.local/share/losos-edgeless-demo/stage2.ts` kann mit
`build`, `demo`, `down` oder `clean` erneut ausgeführt werden. Der Testtreiber
stoppt beide VMs, wenn der Ablauf endet. Alle Optionen und das Aufräumen
beschreibt [die README der Demo](https://github.com/dasmatus/losos/tree/main/nix/demo/edgeless).
