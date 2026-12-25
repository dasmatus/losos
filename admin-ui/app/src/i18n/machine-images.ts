import { defineMessages } from "./define";

/* The disk images on the Machines pane (screens/settings/machine-*.tsx):
 * uploaded from this computer or copied out of LosOS Cloud. */

export default defineMessages({
  // ── This box's images ───────────────────────────────────────────────────
  "machines.images.title": { en: "Your own images", sk: "Vlastné obrazy", de: "Eigene Images" },
  "machines.images.file": { en: "QCOW2 file", sk: "Súbor QCOW2", de: "QCOW2-Datei" },
  "machines.images.name": { en: "Name of the image", sk: "Názov obrazu", de: "Name des Images" },
  "machines.images.efi": {
    en: "Boots with UEFI",
    sk: "Štartuje cez UEFI",
    de: "Startet mit UEFI",
  },
  "machines.images.upload": { en: "Upload", sk: "Nahrať", de: "Hochladen" },
  "machines.images.pickFirst": {
    en: "Pick a QCOW2 file first.",
    sk: "Najprv vyberte súbor QCOW2.",
    de: "Wähle zuerst eine QCOW2-Datei.",
  },
  "machines.images.tooBig": {
    en: "That file is larger than the edge takes ({limit}).",
    sk: "Súbor je väčší, než okrajový server prijme ({limit}).",
    de: "Die Datei ist größer, als der Edge annimmt ({limit}).",
  },
  "machines.images.sending": {
    en: "Sending {name} to the edge, {percent}%",
    sk: "Posielam {name} na okrajový server, {percent} %",
    de: "Sende {name} an den Edge, {percent} %",
  },
  "machines.images.sendingLabel": { en: "Upload", sk: "Nahrávanie", de: "Hochladen" },
  "machines.images.stored": {
    en: "{size} on the edge, needs a {disk} GiB disk",
    sk: "{size} na okrajovom serveri, potrebuje disk {disk} GiB",
    de: "{size} auf dem Edge, braucht {disk} GiB Festplatte",
  },
  "machines.images.notStored": {
    en: "Not uploaded yet",
    sk: "Zatiaľ nenahraný",
    de: "Noch nicht hochgeladen",
  },
  "machines.images.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "machines.images.storedTitle": { en: "Image uploaded", sk: "Obraz nahraný", de: "Image hochgeladen" },
  "machines.images.storedBody": {
    en: "{name} can now be started like any other system.",
    sk: "{name} sa teraz dá spustiť ako ktorýkoľvek iný systém.",
    de: "{name} lässt sich jetzt starten wie jedes andere System.",
  },
  "machines.images.removedTitle": { en: "Image removed", sk: "Obraz odstránený", de: "Image entfernt" },
  "machines.images.caption": {
    en: "QCOW2 only, up to {limit}. The edge keeps the file unencrypted. Its operator can read it, and so can the owner of any box that runs the machine.",
    sk: "Len QCOW2, najviac {limit}. Okrajový server uchováva súbor nezašifrovaný. Môže ho čítať jeho prevádzkovateľ aj vlastník zariadenia, na ktorom stroj beží.",
    de: "Nur QCOW2, bis zu {limit}. Der Edge speichert die Datei unverschlüsselt. Sein Betreiber kann sie lesen, ebenso der Besitzer jeder Box, auf der die Maschine läuft.",
  },

  // ── An image out of LosOS Cloud ─────────────────────────────────────────
  "machines.cloud.button": { en: "From LosOS Cloud", sk: "Z LosOS Cloud", de: "Aus LosOS Cloud" },
  "machines.cloud.pick": {
    en: "Choose a QCOW2 disk image",
    sk: "Vyberte obraz disku QCOW2",
    de: "QCOW2-Image auswählen",
  },
  "machines.cloud.title": {
    en: "Send this image to the edge?",
    sk: "Poslať tento obraz na okrajový server?",
    de: "Dieses Image an den Edge senden?",
  },
  "machines.cloud.readers": {
    en: "A copy of {file} ({size}) leaves this box and is kept on the edge unencrypted. The edge's operator can read it, and so can the owner of any box that runs the machine. Everyone who can use Machines on this box sees its name and can start it. Leave out passwords and private files.",
    sk: "Kópia súboru {file} ({size}) opustí toto zariadenie a na okrajovom serveri zostane nezašifrovaná. Môže ju čítať jeho prevádzkovateľ aj vlastník zariadenia, na ktorom stroj beží. Každý, kto tu môže používať Stroje, uvidí jej názov a môže ju spustiť. Nenechávajte v nej heslá ani súkromné súbory.",
    de: "Eine Kopie von {file} ({size}) verlässt diese Box und liegt unverschlüsselt auf dem Edge. Dessen Betreiber kann sie lesen, ebenso der Besitzer jeder Box, auf der die Maschine läuft. Alle, die auf dieser Box Maschinen nutzen dürfen, sehen ihren Namen und können Maschinen daraus starten. Lass Passwörter und private Dateien draußen.",
  },
  "machines.cloud.send": { en: "Send a copy", sk: "Poslať kópiu", de: "Kopie senden" },
  "machines.cloud.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "machines.cloud.stop": { en: "Stop", sk: "Zastaviť", de: "Stoppen" },
  "machines.cloud.copying": {
    en: "Copying {name} from LosOS Cloud to the edge, {percent}%",
    sk: "Kopírujem {name} z LosOS Cloud na okrajový server, {percent} %",
    de: "Kopiere {name} aus LosOS Cloud auf den Edge, {percent} %",
  },
  "machines.cloud.stopping": {
    en: "Stopping the copy of {name}",
    sk: "Zastavujem kopírovanie {name}",
    de: "Stoppe die Kopie von {name}",
  },
  "machines.cloud.goneTitle": {
    en: "The copy is no longer running",
    sk: "Kopírovanie už nebeží",
    de: "Die Kopie läuft nicht mehr",
  },
  "machines.cloud.goneBody": {
    en: "Your own images shows whether it arrived.",
    sk: "Vo vlastných obrazoch vidíte, či dorazil.",
    de: "Unter Eigene Images steht, ob es angekommen ist.",
  },
  "machines.cloud.copyingLabel": { en: "Copy", sk: "Kopírovanie", de: "Kopie" },
  "machines.cloud.failedTitle": {
    en: "The image was not copied",
    sk: "Obraz sa neskopíroval",
    de: "Das Image wurde nicht kopiert",
  },
  "machines.cloud.brokeOff": {
    en: "The copy stopped before it was finished. Start it again.",
    sk: "Kopírovanie sa zastavilo pred koncom. Spustite ho znova.",
    de: "Die Kopie brach vor dem Ende ab. Starte sie noch einmal.",
  },
});
