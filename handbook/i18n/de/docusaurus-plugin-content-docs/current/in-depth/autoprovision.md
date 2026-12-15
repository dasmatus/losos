---
title: Autoprovision
sidebar_position: 5
mdx:
  format: md
---

# Autoprovision, einschließlich des Netboot-Mediums

Autoprovision ist die Variante des LosOS-Installateurs für Maschinen, die
das Mesh aus dem Netz bootet, und zugleich die Synchronisation, die die
veränderte Box-Konfiguration auf jeder Box des lokalen Mesh gleich hält.
Die drei Teile:

* `losos-ctl provision` — `losos-ctl install` mit einem Zusatzschritt: Die
  Maschine nimmt die Konfiguration des Meshs aus einem *Spiegel*, damit
  eine per Provision installierte Box läuft, was das Mesh läuft, nicht mit
  den Standardwerten.
* `nixosConfigurations.netboot` — die Netboot-Variante des
  Installationsmediums: Kernel, initrd und Squashfs-Store für einen
  PXE/iPXE-Client, dessen Autorun in `losos-ctl provision` endet.
* `losos.autoprovision.enable` — die Synchronisation auf der Box: lososd
  hält `modules/overrides.nix` dieser Box mit demselben Spiegel in Schritt,
  sodass eine auf einer Box angewandte Änderung die anderen erreicht.

## Der Spiegel

Ein Branch einer Git-Adresse, von jeder Box des Mesh ohne Prompt erreichbar
(gewöhnliches http(s), ein Bare-Repository auf einem Pfad, oder eine
SSH-Adresse, die der Daemon ohne Schlüsselfragen öffnet). Alles darauf ist
innerhalb des Mesh geteilt und nichts darauf ist geheim: LUKS-Schlüssel
und Token verlassen nie die Box, der sie gehören.

```
refs/heads/provision
├── modules/overrides.nix                die veränderte Konfiguration des Meshs
└── boxes/
    ├── box-9f13c4ad/install-target.nix  die Hardware der Maschine selbst
    ├── box-9f13c4ad/overrides.nix       die Konfiguration, mit der sie installiert wurde
    └── mattbox/…
```

Eine für Provision gebootete Maschine heißt `box-<first 8 hex of the
machine id>`, solange kein Operator einen Namen wünscht
(`losos-autoprovision --name lease-3`). Im LosOS Repos einer Mesh-Box ist dies
ein weiteres privates Repository-klon: Lege es dort für den Spiegel an oder
zeige auf ein beliebiges Git-Remote-Repo, das das Mesh erreicht.

## Signaturen

Kein Wort auf dem Spiegel wird ungeprüft genommen, also muss dem Transport
niemand vertrauen: einfaches `git://` oder `http://` ist so sicher wie ssh.
Jede Box mit eingeschaltetem Sync hat ihren eigenen Ed25519-Schlüssel (die
Zugangsdaten `mesh-config-key`, im Bereich Zugangsdaten), und jede
Konfiguration, die sie pusht, trägt daneben eine Signatur,
`modules/overrides.nix.sig`, über den Text, den Namen der Box und den
Moment des Pushs.

Eine Box nimmt die Konfiguration des Spiegels nur, wenn all das gilt:

* die Signatur stammt von einem Schlüssel in
  `losos.autoprovision.trustedKeys` oder von der Box selbst;
* sie ist nicht mehr als fünf Minuten vor der Uhr der Box datiert und nicht
  älter als die Konfiguration, die die Box schon hat (ein älterer
  signierter Text, der zurück auf den Spiegel gelegt wird, wird verweigert,
  nicht zurückgerollt);
* sie lässt die Einstellungen, die bestimmen, wem die Box vertraut, so, wie
  sie auf dieser Box sind: `upgradeFlakeUri`, `cache.*`, `autoprovision.*`
  (außer `trustedKeys`), `configRepo.*`, `admin.*`, `backend.*`,
  `hardening.*`, `installer.*`, `access.*`, `proxy.*`, `edge.*`, `keyring`,
  die Edge, die die Box wählt (`edgeGateway.registrarUrl`,
  `tunnelEndpoint`, `tunnelPinFile`, `tokenFile`, `bansFile`) und die
  Modellserver von LosOS Tag (`tag.url`, `tag.meshUrl`). Diese setzt du auf
  jeder Box selbst;
* und danach die Tore, durch die jeder Apply geht.

Alles andere bleibt verweigert, mit dem Grund (und bei einem unbekannten
Schlüssel der Box und dem Schlüssel, die signiert haben) in der Mesh-Zeile
des History-Panels.

Um die Boxen einzutragen, lies den Schlüssel jeder Box (`mesh.key` in
`GET /api/config`) und trage alle auf einer Box ein, der die anderen schon
vertrauen:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` ist die eine autoprovision-Einstellung, die ein Nehmen
mitbringt, also lernen die anderen Boxen die Liste beim nächsten Push
dieser Box. Beim ersten Mal vertraut jede Box nur sich selbst: Setze die
Liste also einmal auf jeder Box, oder provisioniere die anderen von einem
Spiegel, der sie schon führt.

## Provision einer netbooten Maschine

Boote die Maschine mit `boot.ipxe` aus dem Netboot-Image, oder führe den
Befehl von Hand auf einem beliebigen Installationsmedium aus:

```
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
# serve the result over http, point iPXE at boot.ipxe, and
# replace SERVER in it with the netboot server
```

Was eine Provision tut, der Reihe nach:

1. Sie liest den Spiegel (`git ls-remote`, dann ein flacher Fetch des
   Branches `provision`) und nimmt sein `modules/overrides.nix`. Ein
   Spiegel ohne Branch, ein Branch ohne Konfiguration, eine Konfiguration,
   die nicht von einem Schlüssel signiert ist, den das Medium kennt
   (`--mesh-key ed25519:…`, oder `LOSOS_MESH_KEYS` in der Umgebung des
   Medien-Builds), eine, deren eigene `trustedKeys` den signierenden
   Schlüssel nicht führen, oder eine, die dieselbe Formenprüfung nicht
   passiert, die ein Apply auf der Box durchläuft, hält hier an, vor den
   Disks.
2. Das Firmware-Menü, unverändert vom Stick: Es wartet seine 30 Sekunden
   ab und zeigt, was es tun wird.
3. Der normale Installationsplan mit einem Zusatzschritt: Das
   `modules/overrides.nix` des Meshs wird in den Flake-Klon neben das
   erzeugte `modules/install-target.nix` gelegt, sodass die Installation die
   Einstellungen des Meshs baut.
4. Nachdem der Baum auf der Platte ist, schreibt sich die Box selbst in den
   Spiegel, als `boxes/<name>/` auf einem neuen Commit über dem Kopf des
   Branches (nur fast-forward, sodass zwei Maschinen, die gleichzeitig
   provisionieren, widerlegen statt überschreiben). Ein Spiegel, der den
   Eintrag nicht nimmt, ist eine Warnung, nie eine fehlgeschlagene
   Installation.

Die Flags, die die Installation nimmt, nimmt `provision` ebenso: die
Wahlen für die Plattenöffnung (`--tpm`/`--no-tpm`,
`--tang`/`--tang-edge`, `--bios`/`--uefi`, die Drive-Liste) und
`--no-install`. Die Testpfade, aus denen ein vorgefertigtes
Disko-Skript oder `--emit-target` gebildet wird, lehnt es ab, weil diese
den Baum der Box nicht bauen.

Das Medium kann die eigenen Wahlen des Meshs vorgeben, damit niemand an der
Box tippt: `losos.autoprovision.tang` (oder `LOSOS_TANG=URL#THUMBPRINT[,more]`
in der Umgebung des Builds) lässt den Autorun mit `--tang` installieren —
der Disk-Schlüssel ist an den TPM2 *und* den genannten Clevis-Tang-Server
gesiegelt (`tang-show-keys` auf dem Server druckt den Fingerabdruck). Eine
so provisionierte Box lässt sich vom ersten Boot an nicht allein aus ihrer
Platte öffnen; `--tpm`, `--tang-edge` und jedes andere getippte Flag
überschreiben weiterhin die Vorgabe.

## Wie die Boxen im Schritt bleiben

Gib jeder Box den Spiegel unter **Einstellungen → Erweitert**
(`losos.autoprovision.mirror`) oder im Terminal:

```sh
losos options set autoprovision.mirror '<die Git-URL, die das Mesh ohne Abfrage erreicht>'
# optional: der eigene Name der Box auf dem Spiegel, sonst ihr Hostname
losos options set autoprovision.box mattbox
```

Mit gesetztem `mirror` ist die Synchronisation standardmäßig an, also muss
`autoprovision.enable` nicht geändert werden (`modules/autoprovision.nix`).

lososds Konfigurations-Reconciler — derselbe Thread, der das
Konfigurations-Repository auf der eigenen LosOS Repos der Box hält — schaut
auch jede halbe Minute in den Spiegel und entscheidet mit zwei Fakten: der
Text der Box und der Text des Spiegelkopfs gegen das, was die Box von beiden
zuletzt aufgeschrieben hat. Beide bewegt sich → der neuere Schreiber
gewinnt (die Zeit in der Signatur des Kopfs gegen den Moment, in dem
diese Box zuletzt pushte; ein Kopf, dessen Signatur nicht stimmt, verliert). Nur eine Seite bewegt sich → diese Seite ist die
Wahrheit; die Box pusht oder nimmt.

Ein Nehmen geht durch die Prüfungen unter [Signaturen](#signaturen) und
dann durch die Tore, durch die jeder Apply geht — die
Formenprüfung, das Options-Dokument und das Edge-Tor — und wenn etwas
verweigert wird, bleibt es verweigert mit dem Grund in der `mesh`-Zeile des
History-Panels (`GET /api/config`, Feld `mesh`). Keine Box pusht je mit
Kraft. Wenn der Spiegel noch keinen Branch hat, pusht die erste Box, die
hinsieht, ihre eigene Konfiguration als Seed. Und wenn eine
provisionierte Box eine Konfiguration installiert hat, die sich später
bewegt, pusht sie sie beim nächsten Sync zurück und das ganze Mesh baut
nach; genau das ist der Punkt.

Das History-Panel trägt die Antwort des Spiegels
neben die des LosOS Repos-Syncs und des veröffentlichten Branches
(`mesh.sync.state`).

## Das Zusammenspiel

Alle drei Hüter von `/etc/nixos` laufen auf einem Thread des Daemons und
nehmen eine State-Lock, damit sie nicht gegenseitig gleichzeitig
schreiben können:

* LosOS Repos — die eigene Konfiguration der Box, privat
  (`losos.configRepo.enable`), deckt jede Datei, die es führt.
* das veröffentlichte Branch — neue LosOS-Versionen
  ([Install in depth](install.md)).
* der Spiegel — nur das `modules/overrides.nix` des *Meshs*; die Fakten
  einer Maschine kommen nie aus einem `boxes/`-Eintrag zurück.

Ein Spiegel zu veröffentlichen, der für Fremde öffentlich ist, ist genau so
bewusst wie Speicher verleihen: `losos.autoprovision.enable` ist standardmäßig
an, sobald `losos.autoprovision.mirror` konfiguriert ist, und sonst aus; die
Konfiguration des Mesh zu nehmen bedeutet, das zu laufen, was die Boxen
signieren, denen du vertraust.
