import { defineMessages } from "./define";

/* The browser install progress page (src/install/, /install/): the live
 * steps, progress, log and what the box says while it installs itself. */

export default defineMessages({
  // ── Page ──────────────────────────────────────────────────────────────
  "installWatch.title": { en: "Installing LosOS", sk: "Inštaluje sa LosOS", de: "LosOS wird installiert" },
  "installWatch.subtitle": {
    en: "The box is setting itself up. You can close this tab and come back later.",
    sk: "Zariadenie sa pripravuje. Túto kartu môžete zavrieť a vrátiť sa neskôr.",
    de: "Die Box richtet sich ein. Du kannst diesen Tab schließen und später wiederkommen.",
  },

  // ── Box, time and progress ────────────────────────────────────────────
  "installWatch.title.installed": { en: "LosOS is installed", sk: "LosOS je nainštalovaný", de: "LosOS ist installiert" },
  "installWatch.title.failed": { en: "The install failed", sk: "Inštalácia zlyhala", de: "Die Installation ist fehlgeschlagen" },
  "installWatch.target": { en: "{host}, on {drives}", sk: "{host}, na {drives}", de: "{host}, auf {drives}" },
  "installWatch.elapsed": { en: "Time since the installer started", sk: "Čas od spustenia inštalátora", de: "Zeit seit dem Start des Installers" },
  "installWatch.waiting": { en: "Waiting for the installer…", sk: "Čaká sa na inštalátor…", de: "Warte auf den Installer…" },
  "installWatch.measure.copied": { en: "{done} of {total} copied", sk: "Skopírované {done} z {total}", de: "{done} von {total} kopiert" },
  "installWatch.measure.downloaded": { en: "{percent}% downloaded", sk: "Stiahnuté {percent} %", de: "{percent} % heruntergeladen" },

  // ── Steps ─────────────────────────────────────────────────────────────
  "installWatch.steps": { en: "Install steps", sk: "Kroky inštalácie", de: "Installationsschritte" },
  "installWatch.step.pending": { en: "Pending", sk: "Čaká", de: "Ausstehend" },
  "installWatch.step.active": { en: "In progress", sk: "Prebieha", de: "Läuft" },
  "installWatch.step.failed": { en: "Failed", sk: "Zlyhalo", de: "Fehlgeschlagen" },
  "installWatch.step.done": { en: "Done", sk: "Hotovo", de: "Fertig" },

  // ── Log ───────────────────────────────────────────────────────────────
  "installWatch.log.title": { en: "Log", sk: "Záznam", de: "Protokoll" },
  "installWatch.log.empty": {
    en: "The installer has not written anything yet.",
    sk: "Inštalátor zatiaľ nič nezapísal.",
    de: "Der Installer hat noch nichts geschrieben.",
  },
  "installWatch.log.jump": { en: "Jump to latest", sk: "Prejsť na najnovšie", de: "Zum Neuesten springen" },
  "installWatch.log.autoScroll": { en: "Auto-scroll", sk: "Automatické posúvanie", de: "Automatisch scrollen" },

  // ── Notices ───────────────────────────────────────────────────────────
  "installWatch.notice.networkWait": {
    en: "Waiting for the network. {secs}s",
    sk: "Čaká sa na sieť. {secs} s",
    de: "Warte auf das Netzwerk. {secs} s",
  },
  "installWatch.notice.noTpm": {
    en: "This box has no TPM chip, so its disk key sits on the unencrypted boot partition. Anyone who gets hold of the disk can read your files.",
    sk: "Toto zariadenie nemá čip TPM, takže kľúč k disku leží na nešifrovanom zavádzacom oddiele. Ktokoľvek, kto získa disk, si prečíta vaše súbory.",
    de: "Diese Box hat keinen TPM-Chip, daher liegt der Schlüssel zur Festplatte auf der unverschlüsselten Boot-Partition. Wer die Festplatte in die Hände bekommt, kann deine Dateien lesen.",
  },
  "installWatch.notice.rebooting": {
    en: "The box is rebooting and will be reachable at http://{host}.local once it is up.",
    sk: "Zariadenie sa reštartuje a po spustení bude dostupné na http://{host}.local.",
    de: "Die Box startet neu und ist danach unter http://{host}.local erreichbar.",
  },
  "installWatch.notice.installed": {
    en: "The box is ready.",
    sk: "Zariadenie je pripravené.",
    de: "Die Box ist bereit.",
  },
  "installWatch.notice.reconnecting": {
    en: "The live connection dropped. Retrying in the background.",
    sk: "Živé spojenie sa prerušilo. Skúša sa znova na pozadí.",
    de: "Die Live-Verbindung ist unterbrochen. Es wird im Hintergrund erneut versucht.",
  },
  "installWatch.retry": { en: "Reconnect", sk: "Pripojiť znova", de: "Erneut verbinden" },
  "installWatch.error.unknown": {
    en: "The installer did not say why.",
    sk: "Inštalátor neuviedol dôvod.",
    de: "Der Installer hat keinen Grund genannt.",
  },
});
