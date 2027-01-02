---
title: Edge-Föderation
sidebar_position: 6
mdx:
  format: md
---

# Edge-Föderation

Jeder darf neben seinen Boxen eine Edge betreiben ([Edge-Gateway, Edge im
selben LAN](/in-depth/master-proxy.md#edge-on-the-same-lan)). Diese Seite beschreibt,
wie sich eine solche **lokale Edge** an die **offiziellen Edges** anschließt,
damit eine Box dahinter von überall erreichbar ist, wie eine Box wählt,
welche Edge sie nutzt, und wie eine lokale Edge ohne ein zweites
Installations-ISO ausgeliefert wird.

## Die Struktur {#the-shape}

Hub and Spoke. Eine offizielle Edge ist ein **Hub**. Eine vom Benutzer
betriebene Edge ist ein **Spoke**: Sie behält alles, was sie heute hat (den
Registrar, den Tunnel-Endpunkt, die Ankündigung im LAN, optional die
Control Plane des Mesh) und bekommt einen **Uplink** zu einem Hub dazu. Zwei
Standorte, jeder hinter seinem eigenen Spoke, erreichen einander über den
Hub; eine Box verbindet sich nie direkt mit dem Spoke eines anderen Standorts.

![Standort A: Eine Box verbindet sich per QUIC-Tunnel mit Spoke A und meldet sich dort an; Spoke A verbindet sich per QUIC-Uplink mit dem Hub im Internet und meldet die Box mit POST /relay weiter; Standort B ist genauso eingerichtet. Jeder Spoke betreibt Traefik im LAN; der Hub betreibt Traefik mit öffentlichem TLS und routet nach Host(<box>.<zone>).](/img/diagrams/edge-federation-de.svg)

Drei Ebenen, von denen nur zwei föderiert werden:

| Ebene   | Was                                              | Föderiert?                                                                 |
| ------- | ------------------------------------------------ | -------------------------------------------------------------------------- |
| control | Registrar-API: register, heartbeat, join, market | der Spoke leitet seine Boxen an den Hub weiter (`POST /relay`); der Market nicht |
| data    | QUIC-Tunnel + Traefik                            | ein Hop mehr: Hub → Spoke → Box                                            |
| mesh    | Docker Swarm + Hivemind                          | **nein**: jede Edge ist ihr eigenes Swarm-Mesh, siehe „Was lokal bleibt“   |

## Drei Stufen {#three-tiers}

Jede Verbindung, die eine Edge oder eine Box hält, hat eine Stufe, und Box,
Gateway und Hub melden sie alle:

| Stufe     | Verbindung                                                  | Cluster                      |
| --------- | ----------------------------------------------------------- | ---------------------------- |
| primär    | Edge zu Edge: der Uplink eines Gateways zu einer offiziellen Edge | der **Hauptcluster**   |
| sekundär  | Box zu einem lokalen Gateway ihres eigenen Clusters         | ein **sekundärer Cluster**   |
| tertiär   | Box direkt zu einer offiziellen Edge                        | keiner: der Rückfall         |

Eine Box hält selbst nie eine primäre Verbindung. Ihre eigene sieht sie als
`path.tier` in `GET /api/edge` und auf der Mesh-Seite, das Edge-Gateway zeigt
seinen Hub und seine Cluster auf seiner Verwaltungsseite, und der Hub führt
die Gateways des Hauptclusters, jedes auf einer primären Verbindung, in
`main-cluster.json` neben seiner Registry (die Verwaltungsseite eines
Gateways listet die des eigenen Standorts unter **Hauptcluster**).

### Sekundäre Cluster {#secondary-clusters}

Ein Gateway in einem Netzwerk kann ausfallen. Ein **sekundärer Cluster**
besteht aus einem oder mehreren Gateways im selben Netzwerk, die dieselben
Boxen bedienen, damit eine Box erreichbar bleibt, wenn eines davon nicht mehr
antwortet. Er ist Laufzeitzustand und wird auf den Verwaltungsseiten der
Gateways angelegt: **Cluster gründen** auf dem ersten Gateway, das danach den
Namen des Clusters, sein Geheimnis und seine Adresse zeigt; **Cluster
beitreten** auf jedem weiteren Gateway, mit diesen dreien. Die Seite ruft
`PUT /manage/api/gateway/cluster` auf (ein Name allein gründet einen Cluster; Name,
Geheimnis und die Adresse eines anderen Mitglieds treten ihm bei), und
**Verlassen** ruft `DELETE` auf demselben Pfad auf.

Die Cluster-Datei (`losos.edgeGateway.secondary.file`, standardmäßig
`/var/lib/losos-edge/cluster.json`, Modus 0600) enthält den Namen, den
Mitgliedsnamen dieses Edge-Gateways, das gemeinsame Geheimnis und die Gateways,
über die es beigetreten ist. Der Registrar liest sie bei jedem Durchlauf
neu, deshalb brauchen Gründen, Beitreten und Verlassen keinen Neustart. Die Mitglieder gleichen sich alle
`losos.edgeGateway.secondary.interval` über `POST /cluster/secondary/sync` ab,
jede Nachricht mit einem HMAC des Geheimnisses signiert: Jedes Mitglied erhält
die Liste der Boxen, die die anderen eingeschrieben haben, sodass der Token
einer Box auf allen gilt, und die Zeit des letzten Heartbeats jeder Box bei
jedem Mitglied. Nur das Mitglied mit dem neuesten Heartbeat einer Box leitet
sie an den Hub weiter, sodass immer nur ein Mitglied die Route der Box auf dem
Hub setzt. `GET /manage/api/gateway` listet die Mitglieder, die antworten.

`GET /cluster/secondary` liest eine Box von jeder Edge, die sie findet: die
Rolle der Edge, die Stufe der Verbindungen, die sie bedient, ihren Cluster
und Mitgliedsnamen, die Mitglieder, die antworten, und bei einer
offiziellen Edge ihren offiziellen Cluster und ihre Partner. Ein Gateway
ohne Cluster-Datei zählt als eigener Cluster, benannt nach seinem Host.

### Offizielle Cluster und Lastverteilung {#official-clusters-and-load-balancing}

Die offiziellen Edges hinter einem Load Balancer bilden einen
**offiziellen Cluster**. Jede benennt ihn und listet die offiziellen
Edges, die Boxen nutzen dürfen:

```nix
losos.edgeGateway.official = {
  cluster = "eu";
  peers = [
    { cluster = "eu"; url = "https://eu-1.losos.cfd"; tunnel = "eu-1.losos.cfd:2333"; }
    { cluster = "eu"; url = "https://eu-2.losos.cfd"; tunnel = "eu-2.losos.cfd:2333"; }
  ];
};
```

Eine Box fügt die gelisteten Partner, die antworten, zu den Edges hinzu,
die sie gefunden hat. Auf einer tertiären Verbindung bleibt sie bei der
offiziellen Edge, die sie nutzt, solange diese antwortet. Sonst nimmt sie
die, der ein Rendezvous-Hash ihrer Appliance-ID das größte Gewicht gibt.
So verteilen sich die Boxen gleichmäßig über den Cluster, und es wechseln
nur die Boxen einer Edge, die nicht mehr antwortet.

### Sperren {#bans}

Eine Sperre nennt einzelne Edges, ganze offizielle Cluster oder beides:

```json
{ "edges": ["https://eu-1.losos.cfd"], "clusters": ["us"] }
```

Eine Box liest sie bei jedem Scan aus `losos.edgeGateway.bansFile`, eine Edge bei
jedem Uplink-Durchlauf aus `losos.edgeGateway.registrar.bansFile`. Eine fehlende oder
unlesbare Datei sperrt nichts. Eine gesperrte Edge wird nie gewählt. Eine
Box auf einer gesperrten Edge wechselt von selbst zu einer anderen Edge
derselben Stufe, und `GET /api/edge` nennt die verlassene Edge als
`leftBanned`. Ein Gateway, dessen Hub oder dessen offizieller Cluster
gesperrt ist, schreibt seinen Uplink auf einen offiziellen Partner
außerhalb der Sperre um und verwirft den gepinnten Key des alten Hubs.

### Eigene Domains halten eine Box {#custom-domains-hold-a-box}

Eine Box mit einer aktiven eigenen Domain bleibt bei der Edge, die die
Domain bedient. Sie versucht weiter, sich mit dieser Edge zu verbinden, auch
wenn sie nicht antwortet, und wechselt zu keinem anderen Gateway und keiner
anderen Stufe, weil ein Wechsel die Domain kaputt machen würde.
`GET /api/edge` zeigt die Edge als `held`, und ein Wechsel der Box in einen anderen
Cluster (`POST /api/edge/cluster`) antwortet 409 mit `heldByDomain`. Die
einzige Ausnahme ist eine Sperre: Eine Sperre der gehaltenen Edge oder ihres
offiziellen Clusters verschiebt die Box wie jede andere, und die Box wird dann
auf der neuen Edge gehalten. Eine Edge, die diese Box wegen Manipulation
abgeschaltet hat, gilt als gesperrt.

## Hub-Seite: ein Tenant, der weiterleiten darf {#hub-side-a-tenant-that-may-relay}

Ein Spoke ist ein gewöhnlicher Tenant des Hubs mit einem zusätzlichen
Attribut, der Zone, unter der er weiterleiten darf:

```nix
# on the hub (an official edge)
losos.edgeGateway.tenants.acme = {
  hostname = "acme.losos.cfd";           # the spoke's own name, as any tenant
  tokenFile = "/var/secrets/tenant-acme";
  relayZone = "acme.losos.cfd";          # it may relay <label>.acme.losos.cfd
};
```

Der Spoke sendet in regelmäßigen Abständen `POST /relay {appliance_id:
"acme", token, tenants: [{id, hostname}, …]}`, authentifiziert genau wie
`/register` (gleicher Token, gleiche Prüfung in konstanter Zeit, gleiche
Obergrenze für den Body). Der Hub nimmt eine weitergeleitete Box nur an, wenn
ihre ID ein DNS-Label ist und ihr Hostname **genau ein Label unterhalb der
Zone** liegt (`mattbox.acme.losos.cfd`), und hält die Menge der
weitergeleiteten Boxen gleich der zuletzt gesendeten Liste: Eine Box, die
der Spoke nicht mehr aufführt, wird beim nächsten Reconcile entfernt, und ein
Spoke, der nichts mehr sendet, verliert nach Ablauf der Heartbeat-TTL alle
seine Boxen, wie jeder Tenant. Weitergeleitete Einträge stehen in der Registry
des Hubs als `<spoke>.<box>` mit `via: <spoke>`, bekommen einen Port aus
demselben Tunnel-Bereich, einen Traefik-Router `Host(<hostname>)` und einen
Tunnel-Dienst, dessen Token der Token des **Spokes** ist: Der Spoke ist die
authentifizierte Partei, der Hub hält nie den Token einer Box. Der Betreiber
des Hubs bestimmt die Zone, der Spoke wählt die Labels darin; alles andere
wird pro Box abgelehnt, und der Spoke protokolliert es.

:::note[Warum Boxen sich nicht beim Hub registrieren]
Warum registrieren sich die Boxen eines Spokes nicht direkt beim Hub? Weil der
Betreiber des Hubs dann jede Box jedes Standorts führen müsste. Mit einem
lokalen Edge-Gateway braucht die offizielle Edge nur eine Tenant-Zeile pro
Standort.
:::

## Spoke-Seite: der Uplink {#spoke-side-the-uplink}

```nix
# on the local edge
losos.edge = {
  enable = true;
  lan.advertise = true;                     # boxes find it by DNS-SD
  lan.openEnrolment = true;                 # boxes on the LAN enrol themselves
  uplink = {
    enable = true;
    registrarUrl = "https://register.losos.cfd";   # the hub's API
    tunnelEndpoint = "edge.losos.cfd:2333";        # the hub's tunnel port
    id = "acme";                                   # the tenant row above
    tokenFile = "/var/secrets/losos-uplink-token";
  };
};
```

Nachdem der Reconciler des Registrars seine eigenen Traefik-Routen
festgelegt und seine Tunnel-Datei geschrieben hat, leitet er seine **aktiven** Tenants
(registriert, auf der Whitelist oder eingeschrieben, mit Heartbeat) an den
Hub weiter und erzeugt `/etc/losos-tunnel/uplink.json`: eine *Client*-Datei
des Tunnels mit einem Dienst pro weitergeleiteter Box, `local =
127.0.0.1:<Port dieser Box auf diesem Spoke>`, Token = der Uplink-Token. Die
Unit `losos-tunnel-uplink` führt damit denselben Client aus, der auf einer
Box läuft (gestartet von einer Path-Unit, sobald die Datei existiert), und
verbindet sich neu, wenn sich die Datei ändert. Das Tunnel-Zertifikat des
Hubs wird beim ersten Kontakt gepinnt (`GET /tunnel-pin`, vom Registrar
selbst nach `uplink.pinFile` geschrieben), so wie eine Box das ihrer Edge
pinnt. Eine Anfrage an
`https://mattbox.acme.losos.cfd/` erreicht also den Hub, der sie nach dem
Namen im TLS-Hello in seinen Tunnel-Dienst `acme.mattbox` leitet. Sie
durchquert den Uplink zum lokalen Port des Spokes für `mattbox`, durchquert
den Tunnel der Box, und erst die Box beendet TLS mit ihrem eigenen
Zertifikat für den Namen
([Passthrough](master-proxy.md#the-edge-cannot-read-the-traffic)); weder Hub
noch Spoke können sie lesen. Solange die Box dieses Zertifikat nicht hat,
beendet der Hub TLS und die Anfrage wird als einfaches HTTP weitergeleitet.
Zwei Tunnel, ein Name, keine Änderung an der Box.

**Offene Einschreibung** (Open Enrolment) macht eine Standard-Box mit einem
Gateway nutzbar, für das niemand Tokens bereitgestellt hat: Mit
`lan.openEnrolment` wird eine unbekannte Appliance-ID, die `/register`
aufruft, per Trust-on-first-use eingeschrieben. Ihr Token und ihr Hostname
werden unter `/var/lib/losos-registrar/enrolled/` abgelegt, und jede spätere
Anfrage für diese ID muss damit übereinstimmen. Sie gewährt nur die
Mitgliedschaft im Proxy (nie `cluster` oder `market`), wird auf einer Edge
abgelehnt, die sich nicht in einem LAN ankündigt (ein VPS darf sie nie
setzen), und die Ankündigung sagt es (`enrol=open`). `losos-registrar enrol
list|forget --dir /var/lib/losos-registrar/enrolled` (auf einem Gateway
**Beim ersten Kontakt aufgenommen** auf seiner Verwaltungsseite) zeigt eingeschriebene Boxen
an und entfernt sie; eine Box, die noch Heartbeats sendet, schreibt sich mit
dem Token, den sie hält, neu ein, daher ist `forget` für eine Box gedacht, die
dieses Gateway nicht mehr nutzt. Der Hub behält die geschlossene
Einschreibung.

Ein Hostname gehört einer Box. Eine Box kann sich nicht unter einem Namen
einschreiben oder sich in einen umbenennen, den die Whitelist nennt oder
den eine andere Box hält (409), und ein Name, den noch zwei Boxen
beanspruchen, wird zu keiner geleitet. So kann keine Box im LAN den
Verkehr einer anderen übernehmen.

## Die Box: welche Edge, und wenn keine {#the-box-which-edge-and-when-none}

`lososd` findet bereits jede erreichbare Edge (im LAN per DNS-SD, die
konfigurierte offizielle per URL) und weigert sich, das Teilen
einzuschalten, wenn keine da ist. Es wählt einen Pfad nach dieser Regel:

1. **gesperrte Edges fallen zuerst heraus** ([Sperren](#bans));
2. **die Edge einer eigenen Domain**, solange die Box eine hat und die Edge
   nicht gesperrt ist ([Eigene Domains halten eine Box](#custom-domains-hold-a-box));
3. **ein Gateway ihres eigenen sekundären Clusters** (sekundär): das
   genutzte, solange es antwortet, sonst das erste nach Mitgliedsnamen.
   Eine Box, die noch in keinem Cluster ist, tritt dem erreichbaren Cluster
   mit den meisten Gateways bei (bei Gleichstand nach Namen) und behält ihn,
   sodass sie nur dann den Cluster wechselt, wenn ihr Besitzer es auf der
   Mesh-Seite wählt (`POST /api/edge/cluster`). Ein Gateway, das keinen
   Cluster nennt, wird genutzt, aber nie gespeichert;
4. **eine offizielle Edge** (tertiär), per
   [Lastverteilung](#official-clusters-and-load-balancing), oder die
   konfigurierte Edge (`losos.edgeGateway.registrarUrl` und
   `losos.edgeGateway.tunnelEndpoint`), wenn keine als offiziell
   nachgewiesen ist;
5. **keine**: jede Funktion, die von einer Edge abhängt, ist aus: lososd
   stoppt die Tunnel- und Announce-Units und weigert sich, das Teilen
   einzuschalten, und das Market-Relay lehnt Anfragen ab.

`GET /api/edge` liefert die Wahl als `path` (`{name, url, tunnel, source,
tier}`, mit `cluster` und `member` auf einer sekundären Verbindung und
`officialCluster` auf einer tertiären, oder `null`), neben dem
`tunnel`-Endpunkt jeder Edge, den erreichbaren Clustern und dem eigenen
`cluster` der Box. Ist `losos.edgeGateway.tunnel.enable` eingeschaltet, oder hat
ein Administrator die Box mit dem genutzten Gateway verbunden, schreibt `lososd`
den Pfad nach
`/run/losos/edge-path.env` (`LOSOS_EDGE_PATH_URL`, `_TUNNEL`, `_SOURCE`,
`_TIER`, `_CLUSTER`, `_OFFICIAL_CLUSTER`, `_TUNNEL_PIN`) und steuert danach
die beiden Tunnel-Units: Ein Wechsel des Pfads startet `losos-tunnel-client`
und `losos-registrar-announce` neu, ein Wechsel in einen anderen Cluster
zusätzlich `losos-mesh-join` und die Docker-Swarm-Mitgliedschaft,
ohne Pfad wird `/run/losos/edge-none` geschrieben und beide werden gestoppt
(beide Units tragen `ConditionPathExists=!/run/losos/edge-none`, sodass
nichts sie neu startet, bis wieder eine Edge antwortet). Beide Dateien liegen
auf `/run`: Bis zum ersten Scan nach einem Neustart verbinden sich die Units
mit der konfigurierten Edge. Das eigene `ExecStartPre` des Clients pinnt das
Tunnel-Zertifikat jeder Edge in einer eigenen Datei: das der konfigurierten
Edge in `losos.edgeGateway.tunnelPinFile`, das jeder anderen Edge (eines
LAN-Gateways oder eines offiziellen Partners) unter
`/var/secrets/losos-edge-pins/<host>_<port>.pin`. Eine zweite Edge wird
deshalb nie gegen das Zertifikat der ersten geprüft. Der Token der Box ist auf
jedem Weg derselbe. Der Hub hat ihn in seiner Whitelist, ein Gateway speichert
ihn beim ersten Kontakt, und `lososd` erzeugt ihn beim ersten Start, wenn die
Datei fehlt. Ihr öffentlicher Name ist ebenfalls derselbe:
`losos.edgeGateway.hostname` des Besitzers muss ein Label unterhalb der Zone
des Standorts sein (`mattbox.acme.losos.cfd`), damit das Relay ihn annimmt,
und das ist auch der Name, auf den die Apps der Box antworten. Eine Box, die
auf die offizielle Edge zurückfällt, behält über ihre direkte Tenant-Zeile
denselben Namen. Das Market-Relay braucht keinen zusätzlichen Schalter: Es
hängt davon ab, dass eine *offizielle* Edge antwortet, und ist keine
erreichbar, meldet es bereits `available: false`.

`nix/tests/edge-federation.nix` betreibt die drei Maschinen (Hub, Gateway, Box)
und testet genau das: LAN-Pfad, Einschreibung, Uplink, Rückfall, aus,
wieder da. `nix/tests/edge-clusters.nix` betreibt zwei offizielle Edges
eines offiziellen Clusters, zwei Gateways eines sekundären Clusters und
eine Box: den Abgleich im Cluster, die primären Verbindungen, den Wechsel
zwischen den Gateways, den tertiären Rückfall, eine Sperre für die Box und
für ein Gateway und das Halten durch eine eigene Domain.

## Was lokal bleibt {#what-stays-local}

- **Das Mesh.** Hivemind-Replikation und Mesh-Rechenleistung laufen in einem
  Docker-Swarm-Mesh über das verschlüsselte Overlay `losos-mesh`, und dieses
  Mesh ist die Edge, der die Box beigetreten ist. Ein Gateway verwaltet den Swarm
  seines eigenen Standorts (`losos.edgeGateway.cluster.enable`, im Image an), und
  die Boxen dort [treten ihm von selbst bei](docker.md#sharing-switch), sobald sie
  mit ihrem Netzwerk teilen. Der Hub verbindet die Swarm-Meshes zweier Standorte
  nicht, und
  nichts hier leitet die Swarm-Ports 2377/7946 über den Uplink weiter.
  Standortübergreifendes Bündeln ist ein späterer Schritt mit eigenem Entwurf.
- **Der Market.** Handel lehnt die Box ab, solange keine *offizielle* Edge
  erreichbar ist ([Offizielle Edges](/in-depth/master-proxy.md#official-edges)); ein
  Spoke ist nur offiziell, wenn er die Edge-Gateway-Prüfung selbst besteht, und
  eine weitergeleitete Box ist kein Tenant des
  Hubs, daher kann kein `/market/*`-Aufruf in ihrem Namen erfolgen. Das Relay
  macht die Box per HTTP erreichbar und tut sonst nichts.
- **Der Pass.** Ein Spoke leitet `/passport` des Hubs nicht weiter; eine Box
  prüft jede Edge, die sie erreicht, selbst, und eine, die den Market über den
  Hub nutzt, erreicht den Hub selbst, über ihren eigenen Internetzugang.

## Eigene Domains hinter einer lokalen Edge {#custom-domains-behind-a-local-edge}

[Eigene Domains](/in-depth/master-proxy.md#custom-domains) funktionieren auch für eine
Box hinter einer lokalen Edge, unter einer Regel. Nur die offizielle Edge
routet eine Domain. Die lokale Edge bedient nie eine Zone, prüft nie einen
Eintrag und fordert nie ein Zertifikat bei Let's Encrypt an. Sie trägt den
Verkehr der offiziellen Edge zur Box über denselben weitergeleiteten Dienst,
der bereits den eigenen Hostnamen der Box trägt.

Der schwierige Teil ist Vertrauen. Eine lokale Edge ist der Rechner von
irgendjemandem, und ihre `/relay`-Liste sagt „meine Box `mattbox`“. Würde die
offizielle Edge das übernehmen und die Domains von `mattbox` dorthin routen,
könnte jeder mit einem Gateway seine Box nach der eines anderen benennen,
dessen Domain übernehmen und ein gültiges Zertifikat dafür bekommen. Also muss
die Box sagen, hinter welcher lokalen Edge sie steht, und die lokale Edge kann
das nicht für die Box sagen.

Die Box tut das mit einem **Relay-Pass**:

1. Die Box fragt die offizielle Edge nach ihrer Domain-Übersicht, wie sie es
   ohnehin alle zwei Minuten tut, über ihren eigenen Internetzugang und mit
   ihrem eigenen Token. Die Antwort enthält jetzt `relay_pass`,
   `v1.<hour>.<64 hex>`. Der Hex-Teil ist ein HMAC-SHA256 über die Box-ID und
   die Stunde, unter `/var/lib/losos-registrar/relay-pass.key`. Dieser
   Schlüssel verlässt die offizielle Edge nie, und der Registrar erzeugt ihn
   beim ersten Start.
2. lososd schreibt den Pass nach `/run/losos/relay-pass` (nur root) und
   entfernt ihn aus dem, was die Admin-Seite bekommt.
3. `losos-registrar announce` liest die Datei bei jedem Register und
   Heartbeat und sendet den Pass an die Edge, die die Box gerade nutzt. Eine
   lokale Edge hält ihn im Speicher, und nur, wenn er das richtige Format hat.
4. Der Uplink der lokalen Edge sendet den Pass jeder Box mit der Box in
   `POST /relay`. Die offizielle Edge prüft ihn. Ein gültiger Pass bindet die
   Box an diese lokale Edge.

Ein Pass gilt in der Stunde, in der er ausgestellt wurde, und in den zwei
folgenden. Eine lokale Edge, die die Box verlassen hat, kann das zuletzt
Gesehene höchstens so lange wiederholen, und nie über einen neueren Pass
einer anderen lokalen Edge hinweg, denn eine Bindung wechselt nur zu einem
Pass, der mindestens ebenso neu ist. Die lokale Edge kann ihre eigenen Boxen
auch ohne Pass weiterleiten. Sie bekommen dann nur keine Domains.

Zusätzlich zur Bindung muss die Box **im Mesh** sein. Sie muss dem Cluster
dieser offiziellen Edge mit `/cluster/join` beigetreten sein, was ihr
Rechenfenster unter ihrer eigenen ID festhält. Eine Box, die nur einen
Tunnel hat, bekommt ihren Hostnamen und nichts weiter. Und ist die Box
zusätzlich direkt bei der offiziellen Edge registriert, wird der direkte Pfad
genutzt und die lokale Edge nicht.

### Die Routentabelle {#the-route-table}

Der Registrar führt die Tabelle selbst, genauso wie seine Registry. Es muss
keine Datenbank betrieben werden. Jeder Durchlauf des Reconcilers ermittelt,
welche Routen existieren sollen, und baut daraus die Traefik-Router. Ändert
sich die Tabelle, schreibt der Registrar
`/var/lib/losos-registrar/relay-routes.json` neben `registry.json` neu und
protokolliert jede Route, die er hinzufügt oder entfernt:

```json
{
  "bindings": {
    "mattbox": { "spoke": "acme", "epoch": 493281 }
  },
  "routes": [
    { "domain": "cloud.example.org", "tenant": "mattbox", "spoke": "acme", "service": "acme.mattbox" }
  ]
}
```

`bindings` hält fest, über welche lokale Edge jede Box ihren Pass gesendet hat
und aus welcher Stunde der Pass stammt. Diesen Teil liest der Registrar beim
Neustart, sodass die Routen bei seinem ersten Durchlauf wieder bestehen, statt
darauf zu warten, dass jede lokale Edge `/relay` erneut aufruft. Eine Bindung,
deren Pass abgelaufen ist, wird ignoriert. `routes` ist die Tabelle, die diese
Bindungen ergeben haben, geschrieben, damit du sie lesen kannst. Der Registrar
plant sie aus den Bindungen neu und lädt sie nie. Der Name der Box in der Zone
der Edge, `<label>.<zone>`, geht denselben Weg wie ihre Domains, sodass auch
das CNAME-Ziel sie erreicht.

:::note[Die Kopie auf dem Gateway ist nur zum Lesen]
Die lokale Edge bekommt ihre eigenen Zeilen in der Antwort auf `/relay`
zurück. Das Edge-Gateway schreibt sie nach
`/var/lib/losos-registrar/hub-routes.json` und protokolliert jede Änderung.
Diese Datei sagt dir nur, was die offizielle Edge zu deinem Gateway routet.
Nichts auf der lokalen Edge routet danach.
:::

### Einschalten {#turning-it-on}

Auf der offiziellen Edge:

```nix
losos.edgeGateway.dns = {
  enable = true;                 # the zone and custom domains
  relayRoutes.enable = true;     # and the route table
};
```

Sonst läuft nichts dafür. Die Tabellendatei und der Pass-Schlüssel liegen
beide im Statusverzeichnis des Registrars. Auf der lokalen Edge und der Box
ändert sich nichts. Beide nutzen den Pass, sobald auf ihnen ein Build mit
dieser Änderung läuft.

`edge/registrar/tests/domains.rs` testet den ganzen Pfad gegen echte
Registrare. Eine Box hinter einem Gateway bekommt ihre Domain, eine Box
außerhalb des Mesh bekommt nichts, und drei gefälschte Pässe bekommen
nichts. `nix/tests/edge-dns.nix` bootet Maschinen mit der NixOS-Konfiguration.
Es prüft die Schlüsseldatei, `/relay` mit einem Pass, dass die Bindung in
`relay-routes.json` geschrieben wird und dass sie nach einem Neustart des
Registrars noch da ist.

## Auslieferung: das Edge-Gateway auf einem eigenen Rechner {#delivery-the-gateway-on-a-machine-of-its-own}

Das Gateway läuft mit 512 MB Arbeitsspeicher, sein Installer auch. Es hat
nur ein Docker, das des Mesh, wo eine Box mehrere hat, und komprimiert den
Speicher, den gerade nichts benutzt (`modules/edge-memory.nix`).
`nix/tests/edge-memory.nix` prüft das mit einer verbundenen Box, fünfzig
Personen auf ihrer Seite und acht großen Downloads. Virtuelle Maschinen,
KI-Modelle, Tor und I2P brauchen zusätzlichen Speicher.

Drei Formen, eine Konfiguration:

1. **Ein VM-Image**, `nix build .#losos-disk-edge-qcow2` (`nix run
   .#losos-disk-edge-qcow2-run` bootet es in QEMU), an jedes getaggte
   Release als `losos-edge-gateway-<tag>.qcow2` angehängt. Es ist
   `nixosConfigurations.edge-gateway`: das Edge-Modul mit
   `losos.edgeGateway.appliance.enable` (`modules/edge-gateway.nix`), das
   `lan.advertise` und `lan.openEnrolment` setzt, den Uplink zur Laufzeit
   aus `/var/lib/losos-edge/uplink.json` liest, sodass ein Image jedem
   Standort dient, und beim ersten Booten sein eigenes Tunnel-Zertifikat
   erzeugt. Wie eine Box hat es keine Shell: keine Konsolenanmeldung, kein
   SSH, kein root-Passwort. Sein Bildschirm zeigt die Adresse der
   Verwaltungsseite und den Schlüssel, mit dem du dich dort anmeldest. Boote
   es auf Proxmox, libvirt oder VirtualBox mit einer Netzwerkkarte im LAN;
   vom Standard-ISO installierte Boxen finden es innerhalb einer Minute.
   Öffne dann die Verwaltungsseite und trage unter **Hub** die Tenant-Zeile
   ein, die dir der Betreiber des Hubs gegeben hat: die Mandanten-ID, die
   Registrar-URL (zum Beispiel `https://register.losos.cfd`), den
   Tunnel-Endpunkt (`edge.losos.cfd:2333`) und den Token. **Weiterleitung
   beenden** löscht sie. Die Seite ruft `PUT` und
   `DELETE /manage/api/gateway/uplink` auf.
2. **Ein Installer-ISO**, `nix build .#losos-edge-iso`, an jedes Release als
   `losos-edge-gateway-installer-<tag>.iso` angehängt. Es bringt dasselbe
   Gateway auf einen PC. Das Medium und seine Bildschirme sind die des
   Box-Installers, aber es trägt das fertige System
   (`losos.installer.carriedSystem`, `nix/edge-installer/`), sodass die
   Installation es nur kopiert und kein Netz braucht. Es löscht jede
   Festplatte im PC nach einem Countdown von zehn Sekunden, den jede Taste
   abbricht. Das ganze Root-Dateisystem des Gateways ist ein verschlüsseltes
   Volume über diese Festplatten. Ein TPM-2.0-Chip öffnet es. Ohne Chip liegt
   der Schlüssel wie bei einer Box auf der Boot-Partition. Das Gateway
   aktualisiert sich nicht selbst. Du aktualisierst es, indem du ein neueres
   Release installierst, was seine Einstellungen und seine Liste der Boxen
   löscht.
3. **Eine bestehende NixOS-Maschine**: Importiere `nixosModules.edge`
   und setze entweder `losos.edgeGateway.appliance.enable = true` (die
   Konfiguration des Images) oder schreib die Optionen oben von Hand, wie es
   die Zwei-VM-Demo und `nix/tests/edge-lan.nix` tun.

Die Hub-Seite für die offiziellen Edges ist eine Tenant-Zeile pro Standort.
Der Vercel-Host hat dieselbe `/relay`-Route und kann daher für eine Demo
einen Spoke *annehmen*, aber da dort kein Tunnel läuft, braucht der
Datenpfad wie bisher den VPS.
