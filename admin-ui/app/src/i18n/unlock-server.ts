import { defineMessages } from "./define";

/* Settings › Security › Open the disk only at home
 * (screens/settings/unlock-server-section.tsx, handbook reference/tpm). */

export default defineMessages({
  "unlockServer.title": { en: "Open the disk only at home", sk: "Otvárať disk iba doma", de: "Festplatte nur zu Hause öffnen" },
  "unlockServer.intro": {
    en: "The TPM chip opens the disk wherever the box is switched on, for a thief too. With a Tang server on your network, the box also needs that server's answer at every start.",
    sk: "Čip TPM otvorí disk všade, kde zariadenie zapnete, aj zlodejovi. So serverom Tang vo vašej sieti potrebuje zariadenie pri každom štarte aj jeho odpoveď.",
    de: "Der TPM-Chip öffnet die Festplatte überall, wo die Box eingeschaltet wird, auch bei einem Dieb. Mit einem Tang-Server in deinem Netz braucht die Box bei jedem Start auch dessen Antwort.",
  },
  "unlockServer.link": { en: "How this works", sk: "Ako to funguje", de: "So funktioniert es" },
  "unlockServer.url": { en: "Server address", sk: "Adresa servera", de: "Adresse des Servers" },
  "unlockServer.thumbprint": { en: "Thumbprint", sk: "Odtlačok kľúča", de: "Fingerabdruck" },
  "unlockServer.thumbprintDetail": {
    en: "Run tang-show-keys on the server to see it.",
    sk: "Na serveri ho zobrazí príkaz tang-show-keys.",
    de: "Auf dem Server zeigt ihn der Befehl tang-show-keys.",
  },
  "unlockServer.cost": {
    en: "The server has to be on whenever the box starts",
    sk: "Server musí byť zapnutý pri každom štarte zariadenia",
    de: "Der Server muss bei jedem Start der Box laufen",
  },
  "unlockServer.costDetail": {
    en: "That includes the nightly restart. If the server is off, the box waits until someone types the recovery code from Backup at the box itself. Write that code down first.",
    sk: "Platí to aj pre nočný reštart. Ak je server vypnutý, zariadenie čaká, kým niekto priamo pri ňom nezadá kód na obnovenie z panela Záloha. Najprv si ten kód zapíšte.",
    de: "Das gilt auch für den nächtlichen Neustart. Ist der Server aus, wartet die Box, bis jemand direkt an ihr den Wiederherstellungscode aus Sicherung eintippt. Schreib dir den Code vorher auf.",
  },
  "unlockServer.set": { en: "Turn on", sk: "Zapnúť", de: "Einschalten" },
  "unlockServer.saving": {
    en: "Locking the disk to your server",
    sk: "Disk sa viaže na váš server",
    de: "Die Festplatte wird an deinen Server gebunden",
  },
  "unlockServer.server": { en: "Tang server", sk: "Server Tang", de: "Tang-Server" },
  "unlockServer.inUse": {
    en: "The disk opens only with this server",
    sk: "Disk sa otvorí iba s týmto serverom",
    de: "Die Festplatte öffnet sich nur mit diesem Server",
  },
  "unlockServer.inUseDetail": {
    en: "Without it, the box asks for the recovery code on its own screen.",
    sk: "Bez neho si zariadenie na vlastnej obrazovke vypýta kód na obnovenie.",
    de: "Ohne ihn fragt die Box auf ihrem eigenen Bildschirm nach dem Wiederherstellungscode.",
  },
  "unlockServer.waiting": {
    en: "Not in use until the box restarts",
    sk: "Začne platiť až po reštarte zariadenia",
    de: "Gilt erst nach einem Neustart der Box",
  },
  "unlockServer.waitingDetail": {
    en: "The chip can still open the disk alone until the box has started once through the server.",
    sk: "Kým zariadenie raz nenaštartuje cez server, čip stále otvorí disk sám.",
    de: "Bis die Box einmal über den Server gestartet ist, kann der Chip die Festplatte noch allein öffnen.",
  },
  "unlockServer.badgeOn": { en: "On", sk: "Zapnuté", de: "Ein" },
  "unlockServer.badgeWaiting": { en: "Restart needed", sk: "Treba reštart", de: "Neustart nötig" },
  "unlockServer.clear": { en: "Turn off", sk: "Vypnúť", de: "Ausschalten" },
  "unlockServer.clearing": {
    en: "Giving the disk back to the chip",
    sk: "Disk sa vracia čipu",
    de: "Die Festplatte geht zurück an den Chip",
  },
  "unlockServer.installed": { en: "Set when the box was installed", sk: "Nastavené pri inštalácii", de: "Bei der Installation festgelegt" },
  "unlockServer.installedDetail": {
    en: "Only a reinstall changes this server.",
    sk: "Tento server zmení iba nová inštalácia.",
    de: "Nur eine Neuinstallation ändert diesen Server.",
  },
  "unlockServer.dirty": {
    en: "Apply or discard your other changes first.",
    sk: "Najprv použite alebo zahoďte ostatné zmeny.",
    de: "Übernimm oder verwirf zuerst deine anderen Änderungen.",
  },
});
