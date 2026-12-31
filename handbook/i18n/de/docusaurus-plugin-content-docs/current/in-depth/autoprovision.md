---
title: Autoprovision
sidebar_position: 5
mdx:
  format: md
---

# Autoprovision, einschließlich des Netboot-Mediums

Autoprovision installiert LosOS über das Netzwerk auf neuen PCs. Schließe einen
PC an das Netzwerk an, in dem deine Boxen stehen, starte ihn, und er installiert
sich selbst mit den Einstellungen deiner Boxen. Außerdem hält es die
Einstellungen auf allen Boxen des lokalen Meshs gleich.

Ein [Edge-Gateway](edge-federation.md) in diesem Netzwerk kümmert sich um die
PCs. Die Boxen bereiten das Image vor.

## Neue PCs über das Netzwerk

Schalte es einmal pro Netzwerk ein: Öffne die Seite des Edge-Gateways, gehe zu
**Neue PCs** und schalte **LosOS auf neuen PCs installieren** ein. Ab dann gilt:

* ein PC, dessen Festplatten alle leer sind, installiert sich selbst. Niemand
  muss etwas drücken, weder am PC noch auf der Seite;
* ein PC mit Daten auf einer seiner Festplatten wartet und erscheint auf der
  Seite mit **Annehmen**. Vorher wird nichts auf ihn geschrieben. Nach zwei
  Minuten ohne Antwort startet er sein eigenes System. Nimmst du ihn später an,
  installiert er beim nächsten Start aus dem Netzwerk. Die Installation löscht
  alle seine fest eingebauten Festplatten.

Eine Festplatte gilt als leer, wenn ihre ersten und letzten 16 MiB nur Nullen
oder nur Einsen enthalten. Bei einer neuen ist das so. Bei einer, auf der ein
System war, nicht, außer sie wurde gelöscht.

In den Firmware-Einstellungen des PCs muss der Netzwerkstart an sein und vor der
Festplatte kommen, oder du wählst ihn im Startmenü. Secure Boot muss aus sein.
Der PC braucht eine Kabelverbindung, genug Arbeitsspeicher für das
Installationsprogramm (4 GiB) und das Internet, weil es LosOS herunterlädt.

Ein PC, der aus ist oder von seiner eigenen Festplatte startet, fragt das
Netzwerk nach nichts. Das Edge-Gateway kann ihn deshalb nicht anzeigen.

### Was im Netzwerk passiert

1. Solange der Schalter an ist, sendet das Edge-Gateway ein DISCOVER an alle
   (UDP-Port 4793). Es wiederholt das alle 10 Sekunden, bis eine Box antwortet,
   danach alle fünf Minuten.
2. Jede Box, die mit den Gateways des Netzwerks teilt oder
   `losos.autoprovision.enable` an hat, baut das Installations-Image aus ihrer
   eigenen Kopie von LosOS und antwortet mit einem Angebot: wo das Image liegt,
   und ihre signierten Einstellungen. Das erste Bauen kann dauern. Bis dahin
   zeigt die Seite **Bereitet das Image vor**.
3. Ein PC, der aus dem Netzwerk startet, fragt nach einer Startdatei. Die Adresse
   gibt ihm weiterhin der DHCP-Server des Netzwerks, und das Edge-Gateway ergänzt,
   welche Datei er laden soll. Die Einstellungen deines Routers bleiben gleich.
4. Der PC lädt das Image von einer Box. Das Installationsprogramm sieht sich die
   Festplatten an, fragt das Edge-Gateway nach den Einstellungen und prüft ihre
   Signatur.
5. Er installiert wie von einem USB-Stick, startet neu und startet von seiner
   eigenen Festplatte. Das Edge-Gateway schickt einen installierten PC ab dann zu
   seiner eigenen Festplatte, auch wenn er zuerst das Netzwerk fragt.

Die neue Box übernimmt die Einstellungen der Box, die das Image angeboten hat,
aber nicht ihren Namen. Bei späteren Änderungen vertraut sie dem Schlüssel dieser
Box. Die Boxen, die schon da sind, vertrauen der neuen erst, wenn du ihren
Schlüssel einträgst ([Signaturen](#signaturen)).

### Schalte es nur in einem Netzwerk ein, dem du vertraust

* Jeder PC, der bei eingeschaltetem Schalter aus dem Netzwerk startet, bekommt das
  Image und die Einstellungen deiner Boxen. Darin steht kein Passwort, kein Token
  und kein Festplattenschlüssel.
* Der Start selbst ist nicht signiert, wie bei jedem PC, der aus dem Netzwerk
  startet. Ein anderer Rechner im Netzwerk könnte also zuerst antworten.
* Das Edge-Gateway antwortet jedem PC, der aus dem Netzwerk startet. Tut das dort
  schon ein anderer Server, kommen sich beide in die Quere.
* Die neue Box tritt bei wie jede Box an einem Gateway mit offener Anmeldung.

Schalte den Schalter aus, wenn du fertig bist, dann antwortet den PCs nichts mehr.
Eine Edge im Internet bietet das nie an: `losos.edgeGateway.netboot.enable` ist nur
im Image des Edge-Gateways an.

Um es ohne freien PC zu sehen, starte die [Demo in VMs](../start/try-in-vms.md)
und füge ihr einen PC hinzu.

## Signaturen

Jede Konfiguration wird geprüft, bevor eine Box sie nimmt. Jede Box mit
eingeschaltetem Sync und jede, die neuen PCs ein Image anbietet, hat ihren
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
die Liste also einmal auf jeder Box. Ein über das Netzwerk installierter PC vertraut
der Box, von der sein Image kam, schon.

## Das Installationsprogramm von Hand

Das Image ist `nixosConfigurations.netboot`: das Installationsprogramm als Kernel
und initrd, die das ganze System enthält. Es endet in `losos-ctl provision`, das
ist `losos-ctl install` mit den Fragen an das Edge-Gateway davor:

```sh
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
```

`provision` nimmt dieselben Optionen wie eine Installation: wie sich die
Festplatte öffnet (`--tpm`/`--no-tpm`, `--tang`/`--tang-edge`), die Firmware
(`--bios`/`--uefi`) und die Laufwerke. Es hält an, bevor es auf eine Festplatte
schreibt, wenn die Einstellungen nicht von der Box signiert sind, die sie
angeboten hat, oder die Prüfungen eines Apply nicht bestehen.

Ein Image kann deine Wahl für den Festplattenschlüssel enthalten: Mit
`losos.autoprovision.tang` (oder `LOSOS_TANG=URL#THUMBPRINT[,more]` in der
Umgebung des Builds) installiert es mit `--tang`, der Schlüssel ist also an den
TPM2 *und* diesen Clevis-Tang-Server gebunden (`tang-show-keys` auf dem Server gibt
den Fingerabdruck aus). Eine so installierte Box lässt sich nicht allein von ihrer
Festplatte öffnen.

## Wie die Boxen dieselbe Konfiguration behalten {#wie-die-boxen-im-schritt-bleiben}

Jede Box mit `losos.autoprovision.enable` betreibt hivemind und hält darin den
Konfigurationsordner des Meshs. Kopple die Boxen einmal, wie zwei beliebige
hivemind-Boxen gekoppelt werden (eine zeigt einen Code, die andere tippt ihn
ein); von da an sammelt jede Box den Ordner von den Boxen, mit denen sie
gekoppelt ist, über deren verschlüsselte Verbindung. Schalte
den Sync unter **Einstellungen → Erweitert** ein, oder im Terminal:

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
schreibt die erste Box, die ihn prüft, ihre eigene.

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
signieren, denen du vertraust: `losos.autoprovision.enable` ist aus, bis
du es einschaltest, und es erreicht nur die Boxen, die du gekoppelt hast. Ein
über das Netzwerk installierter PC hat es an, wenn die Box es an hat, von der
seine Einstellungen kommen.
