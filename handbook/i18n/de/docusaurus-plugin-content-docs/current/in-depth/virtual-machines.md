---
title: Virtuelle Maschinen
sidebar_position: 4.5
mdx:
  format: md
---

# Virtuelle Maschinen

![Der Bereich Mesh auf einer Box ohne Edge; Maschinen liegt unter Mesh.](@site/docs/img/mesh-none-de.png)

Eine Box, die ihre Festplatte mit dem Mesh teilt, kann im Mesh virtuelle
Maschinen mieten und Maschinen anderer Boxen betreiben. Eine Maschine wird
**pro Replikat** verkauft: Jedes Replikat ist eine Kopie der Maschine mit
eigener Festplatte und läuft einen Monat auf der Box, die es betreibt. Bezahlt
wird über den [Marktplatz](/in-depth/market.md), und jeder Verkauf wird **zur Hälfte**
zwischen der Besitzerin oder dem Besitzer der betreibenden Box und LosOS
geteilt.

Jedes Replikat ist ein Docker-Swarm-Dienst auf der betreibenden Box: ein
Container, in dem QEMU mit dem KVM der Box läuft und sonst nichts. Seine
Festplatte ist ein Docker-Volume auf dieser Box. Der `losos-registrar` des
Edge verkauft die Replikate und legt die Dienste an; in der Admin-Oberfläche
erledigst du alles auf der Seite **Maschinen** (in der Seitenleiste unter
**Mesh**, unter `/machines`).

Auf derselben Seite steht die Maschine, die eine Box für ihre eigene
Besitzerin oder ihren eigenen Besitzer betreibt, für die Agenten von
[T3 Code](/in-depth/t3-code.md).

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
| `notOffered`     | Der Edge verkauft keine Maschinen (`losos.edgeGateway.vms.enable`).     |

## Was du starten kannst {#what-you-can-start}

| Quelle            | Was es ist                                                        |
| ----------------- | ----------------------------------------------------------------- |
| LosOS             | Die LosOS-Demo-Festplatte, geladen als Container-Image und als Swarm-Dienst gestartet |
| Cloud-Images      | Von Quickemu unterstützte Systeme mit fertigem Cloud-Image        |
| Eigenes QCOW2     | Ein Image, das du auf der Seite Maschinen hochlädst oder aus deinen Dateien in LosOS Cloud auswählst |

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
Das Formular schlägt die Schlüssel von cloud-init
[beim Schreiben](../reference/code-editors.md) vor.
Der Registrar gibt es nie zurück, weil es ein Passwort enthalten kann.

### Eigenes QCOW2 {#your-own-qcow2}

Die Seite Maschinen lädt eine QCOW2-Datei direkt auf den Edge und zeigt den
Fortschritt. lososd reicht sie durch, ohne sie zwischenzuspeichern und ohne
seine Sperre zu halten, und der Edge prüft sie schon beim Empfang:

- Sie muss mit dem QCOW2-Header beginnen, sonst antwortet er 415.
- Sie muss in das Limit passen (`losos.edgeGateway.vms.uploadMaxGiB`, standardmäßig
  32 GiB), sonst 413, und ihre virtuelle Festplatte darf höchstens 512 GiB
  groß sein.
- Es müssen ständig Daten ankommen: Nach einer Minute ohne ein Byte wird der
  Upload abgebrochen.

Eine Box kann drei Images behalten. Jedes liegt auf dem Edge unter
`/var/lib/losos-registrar/vm-images/` mit Modus 0600, und jedes Replikat, das
davon startet, importiert es über eine Adresse für genau diesen Zweck, die nur
die eigenen Maschinen der Käuferin oder des Käufers bekommen. Ein Replikat
eines Images bekommt eine Festplatte, die mindestens so groß ist wie die
virtuelle Größe des Images. Setz bei einem Image, das UEFI-Firmware braucht,
den Haken **Startet mit UEFI**; Secure Boot ist in beiden Fällen aus.

### Ein Image aus LosOS Cloud {#an-image-from-losos-cloud}

**Aus LosOS Cloud** auf der Seite Maschinen wählt eine QCOW2-Datei aus deinen
eigenen Dateien dort. Die Seite sagt, wer das Image lesen kann, und wenn du
zustimmst, schickt die Box eine Kopie an den Edge, für die die Prüfungen oben
gelten. Die Box kopiert immer nur ein Image und macht das selbst, du kannst die
Seite also schließen. **Stoppen** bricht die Kopie ab, und der Edge löscht den
Teil, den er schon hatte. Ist die Kopie fertig, steht das Image bei deinen
anderen Images. Die Datei in LosOS Cloud bleibt, wie sie war, und spätere
Änderungen an ihr erreichen die Kopie nicht. Ein Neustart der Box oder ein
Umbau des Systems wie das nächtliche Update beendet eine Kopie: starte sie
danach neu.

## Replikate und Preis {#replicas-and-the-price}

Eine betreibende Box bietet Maschinen mit einem Preis **pro Replikat-Monat**
an und mit der Zahl der Replikate, die sie anbietet (höchstens 16). Wer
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

1. Er wählt für jedes Replikat einen Platz: einen Port auf der betreibenden Box
   und einen auf dem Edge.
2. Er legt das cloud-init der Käuferin oder des Käufers als
   Docker-Swarm-Secret ab, falls es eins gibt.
3. Er legt pro Replikat einen Swarm-Dienst an, `vm-<order>-0`, `-1` und so
   weiter, über das Knoten-Label `losos.appliance` an die betreibende Box
   gebunden. Der Edge schreibt dieses Label selbst, auf den Knoten, dessen Id
   die Box mit ihrem eigenen Token geschickt hat, sodass keine andere Box
   ihren Namen und ihre Maschinen übernehmen kann.

Beim ersten Start lädt der Dienst das Image in sein Volume, prüft es, erstellt
daraus die Festplatte der Maschine und startet sie. Eine Maschine, die anhält,
wird wieder gestartet.

Die Maschine belegt ihre ganze Festplatte auf der Box sofort, sodass sie
später nicht mehr Platz braucht, wenn der Gast sie füllt. Vorher prüft sie, ob
neben Image und Festplatte 8 GiB auf der Box frei bleiben. Wenn nicht, startet
die Maschine nie, und wer sie gekauft hat, bekommt das Geld zurück.

Ist `losos.edgeGateway.vms.domain` gesetzt, stellt Traefik auf dem Edge Port 80
der Maschinen unter `https://vm-<order>.<domain>` bereit, verteilt auf die
Replikate, mit einem Zertifikat von Let's Encrypt. Die Anfragen laufen durch
den eigenen Tunnel der betreibenden Box zum Edge, die Box öffnet dafür also
keinen Port. Ohne Domain haben die Maschinen keine Adresse.

Die Seite Maschinen zeigt jede Maschine mit dem Zustand jedes Replikats
(läuft, wird vorbereitet, angehalten oder fehlgeschlagen) und ihrer Adresse und
fragt alle 15 Sekunden neu, solange ein Replikat noch startet.

**Wenn der Monat um ist**, wird jedes Replikat auf null skaliert
(der Gast bekommt das Signal des Einschaltknopfs, dann wird 80 Sekunden
gewartet). Sobald der Gast aus ist, geht sein Platz an das Angebot zurück. Die
Festplatten bleiben. Sie enthalten die Daten der Käuferin oder des Käufers, und
sie zu löschen entscheidet der Betreiber, wie beim Volume einer
Speicherbestellung.

## Maschinen betreiben {#hosting-machines}

Eine Box betreibt Maschinen, solange sie im Mesh ist, ihre Festplatte teilt
und `losos.vms.host` an ist (Standard). Sie tritt dann mit `--host-vms true`
bei, und der Edge lässt sie Maschinen anbieten. So eine Box lädt das
Image, in dem die Maschinen laufen, aus ihrem eigenen Store, und die
Festplatten der Replikate sind Volumes des eigenen Docker-Daemons des Mesh
(`docker-mesh`, unter `/var/lib/losos-docker/mesh`), auf der verschlüsselten
Datenpartition und außerhalb der Dateien aller Konten.

Wird einer der beiden Schalter ausgeschaltet, endet nur die Vermietung neuer
Maschinen. Bereits gemietete Maschinen laufen weiter und bleiben erreichbar,
bis ihre Miete endet.

:::warning[Maschinen ignorieren das Rechenfenster]
Maschinen laufen 24 Stunden am Tag. Ihre Dienste verlangen das Node-Label des
Rechenfensters nicht, weil eine für einen Monat gekaufte Maschine nicht jeden
Morgen anhalten kann. Biete nur so viele Replikate an, wie die Box neben ihrer
eigenen Arbeit betreiben kann: Swarm lehnt eins ab, für das der Box der
Arbeitsspeicher fehlt.
:::

### Verschachtelte Virtualisierung {#nested-virtualisation}

Die Maschinen brauchen auf der betreibenden Box `/dev/kvm`. Auf einem echten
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

Der Edge selbst betreibt keine Maschine. Der Registrar verbindet sich mit dem
Daemon `docker-mesh` des Edge, dem Manager des Swarm, über dessen Unix-Socket.

Für `domain` richte einen Wildcard-DNS-Eintrag (`*.vms.example.net`) auf den
Edge. Solange Maschinen an sind, ist das Lese-Timeout am öffentlichen
Einstiegspunkt von Traefik auf sechs Stunden erhöht, damit ein großer Upload
nicht abbricht.

## API {#api}

Auf der Box sind das Felder [ihrer API](../reference/api.md):

| Feld                               | Macht                                          |
| ---------------------------------- | ---------------------------------------------- |
| `vms`                              | Katalog, Angebote, Konto, Zustand der Maschinen |
| `vmOrder(input: …)`                | `{listing_id, quantity, image, name, user_data?}` |
| `vmListingCreate(input: …)`        | `{unit_price, capacity}`, pro Replikat-Monat   |
| `vmListingClose(input: …)`         | `{listing_id}`                                 |
| `vmImageRemove(input: …)`          | `{upload_id}`                                  |
| `vmImageCopyStart(input: …)`       | `{path, name, efi?}`, kopiert eine eigene Datei aus LosOS Cloud |
| `vmImageCopy`                      | Wie weit die Kopie der Box ist                 |
| `vmImageCopyStop(id: …)`           | Stoppt diese Kopie oder blendet sie danach aus |

Ein QCOW2 lädst du mit `PUT /api/vms/images?name=&efi=1` hoch, der Body ist die
Datei. Es gilt dasselbe Token wie für die API.

Auf dem Edge, neben dem übrigen `/market/*`: `GET /market/vm-images`
(öffentlich, wie die Liste der Angebote), `POST /market/vms/status`,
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
- Der Edge speichert ein Image unverschlüsselt. Sein Betreiber kann es lesen,
  ebenso der Besitzer jeder Box, auf der eine daraus erstellte Maschine läuft.
- Alle, die auf einer Box die Seite Maschinen nutzen dürfen, sehen die Namen
  ihrer Images und können Maschinen daraus starten.
- Ein Image aus LosOS Cloud kommt nur aus den Dateien der Person, die darum
  bittet. Ein Edge, der die Box verwaltet, kann keines anfordern. Während der
  Kopie sehen alle, die die Seite Maschinen nutzen dürfen, seinen Namen und
  können die Kopie stoppen.
- Ein Image geht nur an den Edge, der sich der Box ausgewiesen hat: Die Box
  prüft seinen TLS-Schlüssel bei jedem Hochladen erneut.
- Das Upload-Ticket erreicht curl über eine temporäre Datei, nicht über die
  Befehlszeile.
- Nichts, was der Registrar tut, löscht eine Festplatte der Käuferin oder des
  Käufers.
- Der Gast ist doppelt isoliert: durch KVM und durch einen Container mit
  schreibgeschütztem Root, in dem QEMU keine Capability hat, dafür einen eigenen
  Filter für Systemaufrufe und einen Benutzer, den kein anderer Prozess hat.
- Ein Gast erreicht das Internet, aber weder die betreibende Box noch ihr
  Heimnetz noch eine andere Maschine. Eine Firewall im Netzwerk-Namespace des
  Daemons lehnt für diesen Benutzer jede private Adresse ab; nur DNS zu den
  Nameservern der Box geht durch. Lädt die Firewall nicht, startet der Daemon
  nicht.
- Die Firewall der betreibenden Box verwirft Zugriffe auf den Port der Maschine
  aus dem lokalen Netz. Nur der eigene Tunnel der Box erreicht ihn.
- Das cloud-init erreicht die betreibende Box als Swarm-Secret, im
  Arbeitsspeicher gehalten. Vor der Person, der die Box gehört, verbirgt das
  nichts, denn sie hat Zugriff auf Festplatte und Arbeitsspeicher der Maschine:
  Lege nichts in eine gemietete Maschine, das ihr Host nicht sehen darf.

## Nicht abgedeckt {#not-covered}

- Keine Konsole im Browser, also keine Installations-ISOs und keine
  Anmeldung außer der, die cloud-init einrichtet.
- Keine Live-Migration: Ein Replikat läuft auf der Box, auf der es verkauft
  wurde.
- Keine Snapshots, keine Größenänderung einer laufenden Maschine, keine
  Größenwahl pro Bestellung.
- Zwei Replikate einer Bestellung können einander nicht erreichen.
