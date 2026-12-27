---
title: TPM und der Festplattenschlüssel
sidebar_position: 4.5
slug: /reference/tpm
---

# TPM und der Festplattenschlüssel

Eine Box ohne TPM-Chip ist weniger sicher als eine mit. Diese Seite erklärt,
was ein TPM ist, wofür LosOS es verwendet und worauf eine Box ohne TPM
verzichtet.

## Was ein TPM ist \{#what-a-tpm-is}

Ein TPM (Trusted Platform Module) ist ein kleiner Sicherheitschip auf dem
Mainboard. Auf den meisten neueren Rechnern ist es statt eines eigenen Chips
Teil der Firmware des Prozessors. Intel nennt das PTT, AMD fTPM. Windows 11
setzt TPM 2.0 voraus, ein mit Windows 11 verkaufter Rechner hat also eines.
Ältere Mini-PCs haben oft ebenfalls eines, manchmal im Firmware-Setup
abgeschaltet.

Der Chip enthält einen eigenen Schlüssel, der ihn nie verlässt. Software
kann dem Chip ein Geheimnis zum Versiegeln übergeben, und nur derselbe Chip
kann es wieder entsiegeln. Ein versiegeltes Geheimnis, das auf einen anderen
Rechner kopiert oder von der Festplatte gelesen wird, ist dort nutzlos.

Genau das braucht eine Box ohne Aufsicht. Sie muss ihre verschlüsselte
Festplatte bei jedem Start entsperren, ohne dass jemand an der Tastatur eine
Passphrase eintippt. Der Schlüssel muss an einem Ort liegen, den die Box
selbst erreicht, und das TPM ist der einzige solche Ort, der nicht die
Festplatte selbst ist.

## Wofür LosOS es verwendet \{#what-losos-uses-it-for}

Das Datenvolume (`/persist`) ist auf jeder Box mit LUKS verschlüsselt. Der
Installer erzeugt einen zufälligen Schlüssel, formatiert das Volume damit und
versiegelt den Schlüssel anschließend mit `systemd-cryptenroll` im TPM. Beim
Start fragt die initrd den Chip nach dem Schlüssel und öffnet das Volume.
Die Boot-Partition enthält kein Geheimnis.

Die Box versiegelt außerdem kleinere Geheimnisse im Chip:

- Den Schlüssel, der das Speicherverzeichnis des Mesh verschlüsselt
  (`modules/fscrypt.nix`).
- Jedes Geheimnis in ihrem Speicher für Zugangsdaten: den Ersatzschlüssel,
  die Schlüssel von LosOS Login und die Schlüssel des Sicherungs-Buckets
  (siehe [Zugangsdaten](credentials.md)).

:::note[Die Wiederherstellungskopie des Schlüssels]
Eine Kopie des Festplattenschlüssels bleibt außerdem im verschlüsselten
Volume unter `/etc/keys/persist-keyfile`. **Reserve nutzen** im Bereich Speicher verwendet sie, um
das Volume zu vergrößern. Von außen kann sie das Volume nicht öffnen, weil
sie darin liegt.
:::

![Abschluss des Installers auf einem Rechner mit TPM2-Chip mit /dev/tpm0 und einem LUKS2-Token systemd-tpm2 auf dem verschlüsselten Volume.](@site/docs/img/install-done-tpm.png)

## Worauf eine Box ohne TPM verzichtet \{#what-a-box-without-a-tpm-gives-up}

Der Installer verschlüsselt das Volume trotzdem auf dieselbe Weise. Was sich
ändert, ist der Ort, an dem der Schlüssel beim Start liegt. Ohne Chip legt
der Installer den Schlüssel als `/crypto_keyfile.bin` in die initrd. Die
initrd liegt auf der Boot-Partition (der ESP), und die Boot-Partition ist
nicht verschlüsselt. Der Schlüssel und das Volume, das er öffnet, liegen auf
derselben Festplatte.

Das hat zwei Folgen.

1. Wer die Festplatte bekommt, kann alles darauf lesen. Das gilt für eine aus
   der Box ausgebaute Festplatte, eine gestohlene Box, ein Festplatten-Image,
   eine zur Reparatur eingeschickte Box und eine alte Festplatte, die ohne
   Löschen verkauft oder weggeworfen wurde. In jedem Fall hängt der Leser die
   ESP ein, kopiert den Schlüssel aus der initrd und öffnet das Volume. Dafür
   braucht es gewöhnliche Linux-Werkzeuge und ein paar Minuten. Offengelegt
   werden die Dateien des Besitzers in LosOS Cloud, die Repositories in LosOS
   Repos, der Admin-Schlüssel und der Rest von `/persist`.
2. Der Speicherschlüssel des Mesh ist nicht in einem Chip versiegelt. Er ist
   eine einfache Datei unter `/var/secrets/losos-shared-key`, auf demselben
   Volume wie die Daten, die er schützt. Eine Kopie von `/persist`, die die Box
   verlässt, enthält den Schlüssel, und ein Fehler, der einen Dienst beliebige
   Dateien als root lesen lässt, legt den Schlüssel und die Daten offen.

Die Netzwerkseite ändert sich nicht. Der LAN-Guard, die Anmeldung, der
Tunnel, die Härtung und die Trennung der beiden Konten funktionieren mit und
ohne Chip gleich.

## Wogegen ein TPM nicht schützt \{#what-a-tpm-does-not-protect-against}

LosOS versiegelt den Schlüssel, ohne ihn an Firmware-Messwerte (PCRs) zu
binden. Die Box aktualisiert ihren Bootloader und Kernel jede Nacht, ohne
dass jemand zusieht. Ein an diese Messwerte gebundener Schlüssel würde nach
einem Update die eigene Festplatte der Box nicht mehr öffnen, und die Box hat
keine Shell, um das zu beheben.

:::warning[Ein Dieb mit der ganzen Box]
Der Chip gibt den Schlüssel an alles heraus, was auf diesem Rechner
startet, auch an den USB-Stick eines Diebes. Ein TPM macht die Festplatte
allein unlesbar. Es hilft nicht mehr, sobald jemand die ganze Box hat, außer
die Box braucht zum Öffnen der Festplatte auch einen Server in ihrem eigenen
Netz (nächster Abschnitt). Das [Sicherheitsmodell](/reference/security-model.md)
führt das als bekannte Einschränkung.
:::

## Wählen, wie die Festplatte entsperrt wird \{#choosing-at-install}

Auf einem Rechner mit TPM2-Chip fragt der Bildschirm des Installers gleich
nach dem Firmware-Menü, bevor er etwas löscht:

| Taste | Wahl                        | Was sie bewirkt                                                                     |
| ----- | --------------------------- | ----------------------------------------------------------------------------------- |
| 1     | Automatic                   | Der Installer entscheidet, wie unten beschrieben.                                   |
| 2     | The TPM chip                | Der Festplattenschlüssel wird nur an den Chip gesiegelt.                            |
| 3     | A key on the boot partition | Kein Schutz für eine Festplatte, die das Haus verlässt.                             |
| 4     | The TPM chip and the edge   | Nur auf einem Medium für eine Edge. Siehe [unten](#opening-the-disk-with-the-edge). |

Drücke die Zahl neben der Wahl. Ohne Antwort in 30 Sekunden nimmt der
Installer Automatic, ein Medium, das allein installiert, wartet also nie.
Ein Rechner ohne Chip bekommt kein Menü: Dort ist die Schlüsseldatei der
einzige Weg.

Automatic siegelt den Festplattenschlüssel an das TPM2 und den
Tang-Schlüssel der Edge des Mediums, wenn diese Edge auf `/health`
antwortet, außer bei einer Installation ohne Edge, die nie eine Edge
verwendet. Sonst siegelt es den Schlüssel nur an das TPM2.

Ein Medium lässt sich auch mit festem Weg bauen: Setze darauf
`losos.installer.unlock` auf `tpm`, `keyfile`, `tang` (mit dem Server in
`losos.installer.unlockTang`) oder `tang-edge`. Es installiert dann auf
diesem Weg und zeigt kein Menü.

## Die Festplatte nur zu Hause öffnen \{#opening-the-disk-only-at-home}

Du kannst eine Box so einrichten, dass der Chip allein nicht reicht. Gib dem
Installer einen Tang-Server im eigenen Netz der Box, mit Adresse und
Fingerabdruck. Der Bildschirm des Installers fragt nicht danach. Baue das
Medium mit `losos.installer.unlock = "tang"` und dem Server in
`losos.installer.unlockTang`, oder starte die Installation von Hand mit
`losos-install --tang http://192.168.1.1:7500#THUMBPRINT`.

Tang ist ein kleiner Schlüsselserver. OpenWrt hat ein Paket `tang`, NixOS
hat `services.tang`. Den Fingerabdruck (Thumbprint) zeigt
`tang-show-keys 7500` auf dem Server. Der Installer prüft den Server daran,
vertraut also beim ersten Kontakt nichts.

Der Installer versiegelt den Festplattenschlüssel dann mit Clevis an das TPM
und den Tang-Server zusammen, statt nur an das TPM. Bei jedem Start holt
sich die Box eine Adresse im kabelgebundenen Netz, fragt den Server und
öffnet die Festplatte nur mit beiden Antworten. Der Server sieht den
Schlüssel nie. Er erfährt nur, dass die Box gestartet ist.

Was sich dadurch ändert:

- Eine Box, die aus ihrem Netz weggetragen wird, öffnet sich nicht, und
  eine Box, deren Server fehlt, auch nicht. Ein Dieb mit der ganzen Box
  bekommt eine Passwortabfrage.
- Die Box fragt den Server bis zu einer Minute lang, dann fragt der
  Bildschirm nach einem Passwort. Gib den Wiederherstellungscode der Box
  ein, den Einstellungen, Sicherung anzeigt. Die Box fügt den Code als
  Passwort hinzu, sobald sie einen hat, und tauscht ihn aus, wenn er sich
  ändert.
- Der Server muss antworten, wann immer die Box startet, auch beim
  nächtlichen Neustart um 00:07. Ist er dann aus, wartet die Box an der
  Abfrage, bis jemand den Code eingibt.
- Die Festplatte allein bleibt unlesbar wie auf jeder Box mit TPM.

Ein Server, den du dem Installer gegeben hast, steht in
`modules/install-target.nix` (`tpm.tang`). Ihn ändert nur eine
Neuinstallation.

### Auf einer schon installierten Box {#on-a-box-that-is-already-installed}

Öffne Einstellungen, Sicherheit, "Festplatte nur zu Hause öffnen". Gib Adresse
und Fingerabdruck des Servers ein und wähle **Einschalten**. Schreib dir vorher
den Wiederherstellungscode aus Einstellungen, Sicherung auf.

Die Box prüft, ob der Server mit diesem Schlüssel antwortet, macht den
Wiederherstellungscode zu einer Passphrase der Festplatte, siegelt den
Festplattenschlüssel und öffnet ihn zur Probe wieder. Schlägt etwas davon fehl,
ändert sich nichts. Danach baut sie sich neu, und die Seite zeigt "Neustart
nötig". Die Einstellung greift in zwei Schritten:

1. Der nächste Start fragt den Server.
2. Ist ein Start über den Server gelungen, entfernt die Box den eigenen Zugang
   des Chips zur Festplatte, und die Seite zeigt "Ein". Bis dahin könnte der
   Chip die Festplatte noch allein öffnen.

**Ausschalten** baut die Box neu und gibt dem Chip seinen eigenen Zugang
zurück. Der Wiederherstellungscode öffnet die Festplatte dann nicht mehr. Das
Zurücksetzen auf Werkseinstellungen tut dasselbe. Startest du im Bootmenü eine
ältere Version aus der Zeit vor dem Einschalten, fragt die Box nach dem
Wiederherstellungscode.

Auf einer Box ohne TPM-Chip fehlt der Abschnitt. Eine Box, die mit einem
Tang-Server oder der Edge installiert wurde, zeigt diesen Server dort an, ohne
dass sich etwas ändern lässt.

![Die Passphrasen-Abfrage beim Start mit dem LosOS-Logo über Please enter passphrase for disk persist.](@site/docs/img/passphrase-prompt.png)

## Die Festplatte über die Edge öffnen \{#opening-the-disk-with-the-edge}

Die [Edge](/in-depth/master-proxy.md) kann statt eines Servers zu Hause oder
zusätzlich dazu der Schlüsselserver sein. Wähle auf dem Bildschirm des
Installers "The TPM chip and the edge". Das Menü bietet es auf einem Medium
für eine Edge an, und Automatic nimmt es von selbst, wenn diese Edge
antwortet. Der Installer holt sich von der Edge ein Schlüsselpaar nur für
diese Box und versiegelt den Festplattenschlüssel dann an das TPM und die
Edge zusammen.

Bei jedem Start holt sich die Box eine Adresse im kabelgebundenen Netz und
fragt die Edge über HTTPS. Die Edge sieht den Festplattenschlüssel nie. Sie
erfährt, dass die Box gestartet ist, und die Adresse, von der sie gefragt
hat. Die sieht sie ohnehin, sobald der Tunnel steht.

Was die Edge gegenüber einem Server zu Hause dazugibt:

- **Eine Seite, die eine gestohlene Box sperrt.** Öffne `/tang/lost` auf der
  Edge, zum Beispiel `https://edge.example.org/tang/lost`, gib den
  Wiederherstellungscode der Box ein und wähle „Meine Box wurde gestohlen“. Der
  Code bleibt im Browser: Die Seite schickt der Edge nur einen Wert, der daraus
  berechnet wird. Ab dann verweigert die Edge den Schlüssel dieser Box, also
  öffnet sie sich nirgends, auch nicht zu Hause, bis du auf derselben Seite
  „Ich habe sie zurück“ wählst. Am eigenen Bildschirm der Box öffnet der
  Wiederherstellungscode sie weiterhin.
- Die Box teilt der Edge diesen Wert mit, sobald Einstellungen, Sicherung
  einen Wiederherstellungscode hat, und erneut, wenn er sich ändert. Das kann
  nur die Box, die den Schlüssel angelegt hat, mit einem Geheimnis, das der
  Installer auf der verschlüsselten Festplatte abgelegt hat.

Die Edge muss antworten, wann immer die Box startet, auch beim nächtlichen
Neustart um 00:07. Sind die Edge oder die Internetverbindung der Box dann
weg, wartet die Box an der Abfrage, bis jemand den Wiederherstellungscode
eingibt.

## Wie man erkennt, in welchem Modus eine Box läuft \{#how-to-tell-which-mode-a-box-is-in}

- Der Bildschirm des Installers nennt die Wahl und warnt auf dem
  Keyfile-Pfad während der Installation und an ihrem Ende, dass kein
  TPM-Chip den Festplattenschlüssel hält.
- Der Bildschirm der Box zeigt unter ihrer Adresse eine Warnung.
- Die Admin-Seiten zeigen eine Warnung unter Einstellungen, Sicherheit und im
  Einrichtungsassistenten, sobald das Passwort gesetzt ist.
- Einstellungen, Erweitert führt `tpm.enable` und den Wert, mit dem die Box läuft.

## Eine Box auf TPM umstellen \{#moving-a-box-to-a-tpm}

Der Installer schreibt den Entsperrmodus in `modules/install-target.nix`.
Die Admin-Seiten können ihn nicht ändern, weil eine Zeile dafür in
`overrides.nix` der des Installers widersprechen würde. Die Umstellung auf ein
TPM erfordert eine Neuinstallation.

1. Kopiere deine Dateien von der Box. Die Neuinstallation formatiert die
   Festplatte.
2. Schalte das TPM im Firmware-Setup ein. Suche nach "TPM",
   "Security Device", "Intel PTT" oder "AMD fTPM", meist unter Security oder
   Advanced.
3. Installiere neu vom [Installer-ISO](/start/install.md). Der Installer findet
   den Chip und fragt, wie die Festplatte sich öffnen soll. Wähle 2 oder
   Automatic.

:::warning[Den swtpm-Zustand beim Image aufbewahren]
Eine VM braucht einen emulierten Chip bei der Installation und bei jedem
späteren Start. Die swtpm-Zeilen stehen unter
[Installation im Detail](/in-depth/install.md#try-it-in-a-vm-bios). Bewahre das
swtpm-Zustandsverzeichnis zusammen mit dem Festplatten-Image auf, sonst kann
die VM ihre Festplatte nicht entsperren.
:::

Der Keyfile-Modus ist in Ordnung für eine VM, eine Testbox oder eine Box,
die nichts Privates enthält. Für echte Dateien eines Besitzers auf einer
Box, die jemals das Haus verlassen könnte, verwende das TPM.
