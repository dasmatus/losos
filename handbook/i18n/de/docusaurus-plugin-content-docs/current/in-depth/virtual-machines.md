---
title: Virtuelle Maschinen
sidebar_position: 4.5
mdx:
  format: md
---

# Virtuelle Maschinen

:::note[Noch nicht verfügbar]
Maschinen lassen sich noch nicht anbieten oder bestellen, weil im Mesh nichts
sie ausführt. Diese Seite beschreibt, wie sie dann verkauft und betrieben
werden. Eine noch einbehaltene Zahlung für eine Maschine geht an die Käuferin
oder den Käufer zurück.
:::

![Der Bereich Mesh auf einer Box ohne Edge; Maschinen liegt unter Mesh.](@site/docs/img/mesh-none-de.png)

Eine Box, die ihre Festplatte mit dem Mesh teilt, kann im Mesh virtuelle
Maschinen mieten und Maschinen anderer Boxen betreiben. Eine Maschine wird
**pro Replikat** verkauft: Jedes Replikat ist eine Kopie der Maschine mit
eigener Festplatte und läuft einen Monat auf der Box, die es betreibt. Bezahlt
wird über den [Marktplatz](/in-depth/market.md), und jeder Verkauf wird **zur Hälfte**
zwischen der Besitzerin oder dem Besitzer der betreibenden Box und LosOS
geteilt.

Die Maschinen laufen als Docker-Swarm-Dienste auf dem Rootless-Docker-Daemon
der Box, mit ihren Festplatten importiert in den gebündelten Hivemind-Speicher
des Mesh über das verschlüsselte Overlay `losos-mesh`. Der `losos-registrar`
des Edge verkauft die Replikate und legt die Maschinen an; in der
Admin-Oberfläche erledigst du alles auf der Seite **Maschinen** (in der
Seitenleiste unter **Mesh**, unter `/machines`).

## Wer es nutzen kann {#who-can-use-it}

Maschinen, zum Mieten wie zum Betreiben, werden nur einer Box angeboten, die
ihre Festplatte teilt (`losos.sharingMyStorage`). lososd prüft das bei jeder
Anfrage: Eine Box, die nicht teilt, bekommt von `GET /api/vms` die Antwort
`{available: false, reason: "notSharing"}`, jede Aktion wird mit 409
abgelehnt, und die Seite zeigt statt des Formulars einen ausgegrauten Satz.

Der Schalter für die Festplattenfreigabe liegt im Bereich Marktplatz (siehe
[Marktplatz](/in-depth/market.md)). Schalte ihn dort ein, und die Seite
Maschinen bietet das Formular an, sobald die Änderung angewendet ist.

Zwei weitere Gründe, die die Seite nennen kann:

| Grund            | Bedeutung                                                        |
| ---------------- | ---------------------------------------------------------------- |
| `noOfficialEdge` | Kein erreichbarer Edge wird von LosOS betrieben, also wird nichts verkauft. |
| `notOffered`     | Der Edge betreibt keine Maschinen (`losos.edgeGateway.vms.enable`).     |

## Was du starten kannst {#what-you-can-start}

| Quelle            | Was es ist                                                        |
| ----------------- | ----------------------------------------------------------------- |
| LosOS             | Die LosOS-Demo-Festplatte, geladen als Container-Image und als Swarm-Dienst gestartet |
| Cloud-Images      | Von Quickemu unterstützte Systeme mit fertigem Cloud-Image        |
| Eigenes QCOW2     | Ein Image, das du auf der Seite Maschinen hochlädst               |

Der Katalog ist `edge/registrar/vm-images.json`, in den Registrar
eingebaut; Betreiber können ihn mit `--vm-catalogue` ersetzen. Er enthält
Ubuntu Server 26.04 und 24.04, Debian 13 und 12, Fedora 43 Cloud, AlmaLinux 10,
Rocky Linux 10, CentOS Stream 10, Arch Linux, openSUSE Tumbleweed, Alpine Linux
und FreeBSD, jeweils von der Download-Adresse des eigenen Projekts.

:::note[Nicht die installierte Appliance]
**Das LosOS-Image ist die Demo-Festplatte, nicht die Appliance.** Es ist
dasselbe `losos-disk-qcow2`, das das Release veröffentlicht, ohne
Festplattenverschlüsselung und ohne zustandslose Wurzel (siehe
`nix/disk-images.nix`). Es startet mit UEFI und braucht 4 GiB
Arbeitsspeicher, weil es die Dienste der Box und LosOS Cloud betreibt. Der
Release-Job veröffentlicht es als Container-Image und verschiebt den Tag
`stable`, auf den sich der Katalog bezieht.
:::

**Der Großteil der Quickemu-Liste wird nicht angeboten.** Diese Systeme gibt
es nur als Installations-ISO, und eine Installation braucht eine Konsole im
Browser, die die Seite noch nicht hat. Die Seite führt sie unter "Systeme noch
nicht im Angebot" auf, zusammen mit den wenigen, die aus einem anderen Grund
fehlen (macOS, dessen Lizenz nur Apple-Hardware erlaubt; Windows, das eine
Lizenz und eine Konsole braucht; und ein paar, deren Cloud-Images keine feste
Adresse haben oder in einem Archiv kommen, das der Importer nicht lesen kann).

Ein Cloud-Image liest **cloud-init**, deshalb nimmt das Bestellformular ein
optionales `#cloud-config`-Dokument oder Skript (bis 16 KiB) an, das die
Maschine beim ersten Start ausführt, etwa um einen SSH-Schlüssel einzurichten.
Der Registrar gibt es nie zurück, weil es ein Passwort enthalten kann.

### Eigenes QCOW2 {#your-own-qcow2}

Die Seite Maschinen lädt eine QCOW2-Datei direkt auf den Edge und zeigt den
Fortschritt. lososd reicht sie durch, ohne sie zwischenzuspeichern und ohne
seine Sperre zu halten, und der Edge prüft sie schon beim Empfang:

- Sie muss mit dem QCOW2-Header beginnen, sonst antwortet er 415.
- Sie muss in das Limit passen (`losos.edgeGateway.vms.uploadMaxGiB`, standardmäßig
  32 GiB), sonst 413, und ihre virtuelle Festplatte darf höchstens 512 GiB
  groß sein.
- Sie muss in Bewegung bleiben, denn eine Minute ohne ein Byte bricht ab.

Eine Box kann drei Images behalten. Jedes liegt auf dem Edge unter
`/var/lib/losos-registrar/vm-images/` mit Modus 0600, und jedes Replikat, das
davon startet, importiert es über eine Adresse für genau diesen Zweck, die nur
die eigenen Maschinen der Käuferin oder des Käufers bekommen. Ein Replikat
eines Images bekommt eine Festplatte, die mindestens so groß ist wie die
virtuelle Größe des Images. Setz bei einem Image, das UEFI-Firmware braucht,
den Haken **Startet mit UEFI**; Secure Boot ist in beiden Fällen aus.

## Replikate und Preis {#replicas-and-the-price}

Eine betreibende Box bietet Maschinen mit einem Preis **pro Replikat-Monat**
an und mit der Zahl der Replikate, die sie betreiben will (höchstens 50). Wer
kauft, wählt ein System, einen Namen, ein Angebot und eine Zahl von Replikaten
(höchstens 10 und nicht mehr, als frei sind) und bezahlt die USDC-Rechnung mit
der Wallet im Bereich Markt.

Alle Replikate auf einem Edge sind gleich groß: `losos.edgeGateway.vms.cpu` vCPU,
`memoryMiB` Arbeitsspeicher und `diskGiB` Festplatte (standardmäßig 1, 2048
und 20), oder mehr, wo ein Image mehr verlangt.

**Die Aufteilung ist fest auf 50 %.** Die Zahlung für eine Maschine wird wie
jeder andere Verkauf auf dem Marktplatz zurückgehalten, bis der Monat der
Käuferin oder des Käufers endet, mit einer Gebühr von genau der Hälfte des
Betrags; geht die betreibende Box zu lange offline, bekommt die Käuferin oder
der Käufer den Anteil zurück, der nicht geliefert wurde (siehe
[Bezahlte Zeiträume und Erstattungen](market.md#paid-periods-and-refunds)).
Die `losos.edgeGateway.market.feeBps` des Betreibers gilt für Maschinen nicht, und die
Edge stellt keine Maschinenrechnung mit einer anderen Gebühr aus. Bei
6,00 USD pro Replikat-Monat kosten drei Replikate 18,00 USD; die betreibende
Box bekommt 9,00 und LosOS behält 9,00.

## Nach der Zahlung {#after-payment}

Sobald die Edge die Zahlung auf der Chain bestätigt hat, macht der Reconciler des Registrars
Folgendes:

1. Er legt im Mesh den Label-Bereich `market-<buyer id>` an, falls es ihn noch
   nicht gibt.
2. Er legt pro Replikat einen Docker-Swarm-Dienst an, `vm-<order>-0`, `-1` und
   so weiter, über das Node-Label `losos.dev/appliance` an die betreibende Box
   gebunden, jede mit eigener Festplatte, die der Volume-Bereiter des Swarm in
   den Hivemind-Pool `losos-vm-local` importiert.
3. Er legt vor den Replikaten einen Docker-Swarm-Dienst auf Port 80 an,
   veröffentlicht über das eingebaute Routing Mesh.

Ist `losos.edgeGateway.vms.domain` gesetzt, stellt Traefik auf dem Edge diesen
Dienst unter `https://vm-<order>.<domain>` bereit, verteilt auf die
Replikate, mit einem Zertifikat von Let's Encrypt. Ohne die Option haben die
Maschinen keine öffentliche Adresse.

Die Seite Maschinen zeigt jede Maschine mit dem Zustand jedes Replikats
(läuft, startet, kopiert die Festplatte, pausiert, angehalten oder
fehlgeschlagen) und ihrer Adresse und fragt alle 15 Sekunden neu, solange ein
Replikat noch hochfährt.

**Wenn der Monat um ist**, wird jedes Replikat auf null skaliert
(`replicas: 0`), und sein Platz geht an das Angebot zurück. Die
Festplatten bleiben. Sie enthalten die Daten der Käuferin oder des Käufers,
und sie zu löschen entscheidet der Betreiber, wie beim Volume einer
Speicherbestellung.

## Maschinen betreiben {#hosting-machines}

Eine Box betreibt Maschinen, solange sie im Mesh ist, ihre Festplatte teilt
und `losos.vms.host` an ist (Standard). Sie tritt dann mit `--host-vms true`
bei, und der Edge lässt sie Maschinen anbieten. Auf so einer Box werden die
Kernelmodule `kvm-intel`, `kvm-amd`, `tun` und `vhost_net` geladen, und die
Festplatten der Replikate liegen unter `losos.edgeGateway.vms.hostPath` (standardmäßig
`/home/shared/vms`), im Home des geteilten Benutzers und damit in der
geteilten Datendomäne.

:::warning[Maschinen ignorieren das Rechenfenster]
Maschinen laufen rund um die Uhr. Docker-Swarm-Platzierungsbedingungen und
der Festplatten-Bereiter tolerieren das Label des Rechenfensters, weil eine
für einen Monat gekaufte Maschine nicht jeden Morgen anhalten kann. Biete nur so viele
Replikate an, wie die Box neben ihrer eigenen Arbeit tragen kann.
:::

### Verschachtelte Virtualisierung {#nested-virtualisation}

Die Maschinendienste brauchen auf der betreibenden Box `/dev/kvm`. Auf einem echten
Mini-PC ist das VT-x oder AMD-V des Prozessors. Eine Box, die selbst eine
virtuelle Maschine ist, braucht von ihrem Host **verschachtelte
Virtualisierung** (`kvm_intel nested=1` oder `kvm_amd nested=1` und
`-cpu host` in QEMU). Ohne sie kann der Betreiber
`losos.edgeGateway.vms.useEmulation` setzen, dann laufen die Replikate in Software.
Sie starten, aber langsam, und das ist zum Ausprobieren gedacht, nicht zum
Verkaufen.

## Einrichtung durch den Betreiber {#operator-setup}

Auf dem Edge:

```nix
losos.edge = {
  market.enable = true;   # machines are sold on the market
  cluster.enable = true;  # and run on the mesh
  vms = {
    enable = true;
    domain = "vms.example.net"; # optional: https://vm-<order>.vms.example.net
    # cpu = 1; memoryMiB = 2048; diskGiB = 20; uploadMaxGiB = 32;
    # useEmulation = true;      # only without /dev/kvm on the hosts
  };
};
```

`modules/edge-vms.nix` installiert die Maschinen-Runtime im Docker-Swarm-Mesh
der Edge: ein QEMU/KVM-Image, das als Swarm-Dienst startet, und einen
Festplatten-Importer, der jedes hochgeladene QCOW2 in ein Volume im
Hivemind-Pool `losos-vm-local` verwandelt, das eine Festplatte erst bindet,
wenn ihr Dienst platziert ist, und nie eine löscht. Der Registrar darf
Swarm-Dienste und -Volumes lesen, anlegen und ändern.

Für `domain` richte einen Wildcard-DNS-Eintrag (`*.vms.example.net`) auf den
Edge. Solange Maschinen an sind, ist das Lese-Timeout am öffentlichen
Einstiegspunkt von Traefik auf sechs Stunden erhöht, damit ein großer Upload
nicht abbricht.

## API {#api}

Auf der Box (mit Bearer-Token, hinter der Sperre nur für das LAN):

| Route                              | Macht                                          |
| ---------------------------------- | ---------------------------------------------- |
| `GET /api/vms`                     | Katalog, Angebote, Konto, Zustand der Maschinen |
| `POST /api/vms/orders`             | `{listing_id, quantity, image, name, user_data?}` |
| `POST /api/vms/listings`           | `{unit_price, capacity}`, pro Replikat-Monat   |
| `POST /api/vms/listings/close`     | `{listing_id}`                                 |
| `PUT /api/vms/images?name=&efi=1`  | Lädt ein QCOW2 hoch (der Body ist die Datei)   |
| `POST /api/vms/images/remove`      | `{upload_id}`                                  |

Auf dem Edge, neben dem übrigen `/market/*`: `GET /market/vm-images`
(öffentlich, wie das Regal), `POST /market/vms/status`,
`POST /market/vm-images/ticket`, `POST /market/vm-images/remove` und die
beiden Übertragungsrouten `PUT /market/vm-images/upload/<ticket>` und
`GET /market/vm-images/fetch/<token>`, die statt eines Mandanten-Tokens
Berechtigungen annehmen und höchstens vier Übertragungen gleichzeitig
zulassen.

## Sicherheitseigenschaften {#safety-properties}

- Eine Box, die ihre Festplatte nicht teilt, kann weder mieten noch
  betreiben; lososd lehnt ab, bevor der Edge gefragt wird.
- Der Edge nimmt Maschinenangebote nur von einer Box im Mesh an, die meldet,
  dass sie Maschinen betreibt.
- Die Gebühr eines Maschinenverkaufs ist die Hälfte, in die
  Escrow-Rechnung geschrieben.
- Ein hochgeladenes Image ist nur über eine 64-stellige Berechtigung
  erreichbar, die nur in die eigenen Festplatten der Käuferin oder des Käufers
  geschrieben wird; das Upload-Ticket gilt einmal und eine Stunde lang.
- Das Upload-Ticket erreicht curl über eine temporäre Datei, nicht über die
  Befehlszeile.
- Nichts, was der Registrar tut, löscht eine Festplatte der Käuferin oder des
  Käufers.

## Nicht abgedeckt {#not-covered}

- Keine Konsole im Browser, also keine Installations-ISOs und keine
  Anmeldung außer der, die cloud-init einrichtet.
- Keine Live-Migration: Ein Replikat läuft auf der Box, auf der es verkauft
  wurde.
- Keine Snapshots, keine Größenänderung einer laufenden Maschine, keine
  Größenwahl pro Bestellung.
- Die VM-Tests starten keine echte Maschine; die Tests des Registrars
  spielen Bestellung, Upload und Bereitstellung gegen einen falschen
  Swarm-Manager und eine falsche Chain durch.
