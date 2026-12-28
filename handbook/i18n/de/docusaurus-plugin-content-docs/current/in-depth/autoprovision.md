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
* `losos.autoprovision.enable` — die Synchronisation auf der Box: lososd hält
  `modules/overrides.nix` dieser Box auf demselben Stand wie auf den Boxen,
  mit denen sie in [hivemind](hivemind.md) gekoppelt ist, sodass eine auf
  einer Box angewandte Änderung die anderen erreicht.

## Der Spiegel

Der Spiegel dient nur Maschinen, die noch kein System haben: eine netbootete
Maschine hat keine gekoppelte Box, die sie fragen könnte. Installierte Boxen
behalten über hivemind dieselbe Konfiguration ([Wie die Boxen dieselbe
Konfiguration behalten](#wie-die-boxen-im-schritt-bleiben)). Er ist ein Branch
einer Git-Adresse, von jeder Box des Mesh ohne Prompt erreichbar (gewöhnliches
http(s), ein Bare-Repository auf einem Pfad, oder eine SSH-Adresse, die der
Daemon ohne Schlüsselfragen öffnet). Alles darauf ist innerhalb des Mesh
geteilt und nichts darauf ist geheim: LUKS-Schlüssel und Token verlassen nie
die Box, der sie gehören.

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

Jede Konfiguration wird geprüft, bevor eine Box sie nimmt, also muss weder dem
Spiegel noch einer gekoppelten Box jemand vertrauen: einfaches `git://` oder
`http://` ist so sicher wie ssh. Jede Box mit eingeschaltetem Sync hat ihren
eigenen Ed25519-Schlüssel (die Zugangsdaten `mesh-config-key`, im Bereich
Zugangsdaten), und jede Konfiguration, die sie schreibt, hat daneben eine
Signatur, `modules/overrides.nix.sig`, über den Text, den Namen der Box und
den Moment des Schreibens.

Eine Box nimmt die Konfiguration des Meshs nur, wenn all das gilt:

* die Signatur stammt von einem Schlüssel in
  `losos.autoprovision.trustedKeys` oder von der Box selbst;
* sie ist nicht mehr als fünf Minuten vor der Uhr der Box datiert und nicht
  älter als die Konfiguration, die die Box schon hat (ein älterer
  signierter Text, der zurückgelegt wird, wird verweigert,
  nicht zurückgerollt);
* sie lässt die Einstellungen, die bestimmen, wem die Box vertraut, so, wie
  sie auf dieser Box sind: `upgradeFlakeUri`, `cache.*`, `autoprovision.*`
  (außer `trustedKeys`), `configRepo.*`, `admin.*`, `backend.*`,
  `hardening.*`, `installer.*`, `access.*`, `proxy.*`, `edge.*`, `keyring`,
  die Edge, mit der sich die Box verbindet (`edgeGateway.registrarUrl`,
  `tunnelEndpoint`, `tunnelPinFile`, `tokenFile`, `bansFile`) und die
  Modellserver von LosOS Tag (`tag.url`, `tag.meshUrl`). Diese setzt du auf
  jeder Box selbst;
* und danach besteht sie die Prüfungen, die jeder Apply ausführt.

Alles andere bleibt verweigert, mit dem Grund (und bei einem unbekannten
Schlüssel der Box und dem Schlüssel, die signiert haben) in der Mesh-Zeile
des History-Panels.

Um die Boxen einzutragen, frage [die API](../reference/api.md) jeder Box mit
`{ configHistory { mesh { key } } }` nach ihrem Schlüssel und trage alle
Schlüssel auf einer Box ein, der die anderen schon vertrauen:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` ist die eine autoprovision-Einstellung, die eine Box von einer
anderen übernimmt, also bekommen die anderen Boxen die Liste beim nächsten
Schreiben dieser Box. Beim ersten Mal vertraut jede Box nur sich selbst: Setze
die Liste also einmal auf jeder Box, oder provisioniere die anderen von einem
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
   `modules/overrides.nix` des Meshs wird in den Flake-Klon neben das erzeugte
   `modules/install-target.nix` kopiert, sodass die Installation die
   Einstellungen des Meshs baut.
4. Nachdem der Baum auf der Platte ist, schreibt sich die Box selbst in den
   Spiegel, als `boxes/<name>/` auf einem neuen Commit über dem Kopf des
   Branches (nur fast-forward, sodass bei zwei Maschinen, die gleichzeitig
   provisionieren, der zweite Push abgelehnt wird und nichts überschreibt).
   Ein Spiegel, der den Eintrag nicht nimmt, ist eine Warnung, nie eine
   fehlgeschlagene Installation.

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

## Wie die Boxen dieselbe Konfiguration behalten {#wie-die-boxen-im-schritt-bleiben}

Jede Box mit `losos.autoprovision.enable` betreibt hivemind und hält darin den
Konfigurationsordner des Meshs. Kopple die Boxen einmal, wie zwei beliebige
hivemind-Boxen gekoppelt werden (eine zeigt einen Code, die andere tippt ihn
ein); von da an sammelt jede Box den Ordner von den Boxen, mit denen sie
gekoppelt ist, über deren verschlüsselte Verbindung. Eine aus einem Spiegel
provisionierte Box hat den Sync standardmäßig an; auf jeder anderen Box
schalte ihn unter **Einstellungen → Erweitert** ein, oder im Terminal:

```sh
losos options set autoprovision.enable true
# optional: der eigene Name der Box im Ordner, sonst ihr Hostname
losos options set autoprovision.box mattbox
```

Jede Box schreibt nur ihre eigene Kopie, `<box>/modules/overrides.nix`
neben ihrer Signatur, also schreiben zwei Boxen nie dieselbe Datei, und der
Ordner wird auf jeder Box gleich zusammengeführt. Der Schlüssel des Ordners
ist auf jeder Box derselbe und kein Geheimnis: er hält, was `/etc/nixos`
jeder Mesh-Box hält, und was genommen wird, entscheiden die Signaturen,
nicht der Schlüssel.

Der Konfigurationsabgleich von lososd — derselbe Thread, der das
Konfigurations-Repository auf dem eigenen LosOS Repos der Box hält — sammelt
den Ordner jede halbe Minute und wählt die neueste Kopie, deren Signatur
gültig ist (nach signierter Zeit, dann nach Boxname, sodass jede Box dieselbe
wählt). Er vergleicht den Text der Box und diese Kopie mit dem, was er zuletzt
von beiden festgehalten hat. Haben sich beide geändert, gilt die Kopie mit der
späteren Signatur. Hat sich nur eine Seite geändert, gilt diese Seite, und die
Box schreibt entweder ihre eigene Kopie oder übernimmt die entfernte. Eine
Kopie mit ungültiger Signatur wird ignoriert und im Bericht genannt, und eine
gültige Kopie wird trotzdem verwendet.

Ein Nehmen durchläuft die Prüfungen unter [Signaturen](#signaturen) und dann
die Prüfungen, die jedes Apply durchläuft — die Formprüfung, das
Optionsdokument und das Edge-Tor — und wird etwas abgelehnt, bleibt es
abgelehnt, mit dem Grund in der Mesh-Zeile des Verlaufs-Bereichs (`GET
/api/config`, Feld `mesh`). Hält der Ordner noch keine signierte Kopie,
schreibt die erste Box, die ihn prüft, ihre eigene. Und wenn eine
provisionierte Box eine Konfiguration installiert, die sich später ändert,
schreibt der nächste Sync sie, und jede Box baut damit neu; dafür ist der Sync
da.

## Das Zusammenspiel

Alle drei Aufgaben, die `/etc/nixos` schreiben, laufen auf einem Daemon-Thread
und nehmen die eine Zustandssperre, also können sie nicht gleichzeitig
schreiben:

* LosOS Repos — die *eigene* Konfiguration dieser Box, privat
  (`losos.configRepo.enable`), über jede Datei, die sie hält.
* der veröffentlichte Branch — neue LosOS-Versionen
  ([Installation im Detail](install.md)).
* der Ordner des Meshs — nur das `modules/overrides.nix` des *Mesh*;
  Maschinendaten werden dort nie gespeichert.

Die Konfiguration eines Meshs zu nehmen heißt, auszuführen, was die Boxen
signieren, denen du vertraust: `losos.autoprovision.enable` ist aus, solange
die Box nicht aus einem Spiegel provisioniert wurde oder du es einschaltest,
und es erreicht nur die Boxen, die du gekoppelt hast.
