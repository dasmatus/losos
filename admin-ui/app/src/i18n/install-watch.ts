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
  "installWatch.footer": {
    en: "This page updates itself. No account is needed.",
    sk: "Táto stránka sa aktualizuje sama. Účet nie je potrebný.",
    de: "Diese Seite aktualisiert sich selbst. Du brauchst kein Konto.",
  },

  // ── Target and progress ───────────────────────────────────────────────
  "installWatch.host": { en: "Box", sk: "Zariadenie", de: "Box" },
  "installWatch.target": { en: "Target drives", sk: "Cieľové disky", de: "Zieldatenträger" },
  "installWatch.elapsed": { en: "Elapsed time", sk: "Uplynulý čas", de: "Verstrichene Zeit" },
  "installWatch.waiting": { en: "Waiting for the installer…", sk: "Čaká sa na inštalátor…", de: "Warte auf den Installer…" },
  "installWatch.progress": { en: "Progress", sk: "Priebeh", de: "Fortschritt" },
  "installWatch.progress.working": { en: "Working…", sk: "Pracuje sa…", de: "Arbeitet…" },

  // ── Badges ────────────────────────────────────────────────────────────
  "installWatch.status.installing": { en: "Installing", sk: "Inštaluje sa", de: "Wird installiert" },
  "installWatch.status.installed": { en: "Installed", sk: "Nainštalované", de: "Installiert" },
  "installWatch.status.failed": { en: "Failed", sk: "Zlyhalo", de: "Fehlgeschlagen" },
  "installWatch.connection.connecting": { en: "Connecting", sk: "Pripája sa", de: "Verbindet" },
  "installWatch.connection.live": { en: "Live", sk: "Naživo", de: "Live" },
  "installWatch.connection.reconnecting": { en: "Reconnecting", sk: "Znova sa pripája", de: "Verbindet erneut" },
  "installWatch.connection.rebooting": { en: "Rebooting", sk: "Reštartuje sa", de: "Startet neu" },

  // ── Steps ─────────────────────────────────────────────────────────────
  "installWatch.steps": { en: "Install steps", sk: "Kroky inštalácie", de: "Installationsschritte" },
  "installWatch.step.pending": { en: "Pending", sk: "Čaká", de: "Ausstehend" },
  "installWatch.step.active": { en: "In progress", sk: "Prebieha", de: "Läuft" },
  "installWatch.step.done": { en: "Done", sk: "Hotovo", de: "Fertig" },

  // ── Log ───────────────────────────────────────────────────────────────
  "installWatch.log.title": { en: "Live log", sk: "Živý záznam", de: "Live-Protokoll" },
  "installWatch.log.empty": {
    en: "The installer has not written anything yet.",
    sk: "Inštalátor zatiaľ nič nezapísal.",
    de: "Der Installer hat noch nichts geschrieben.",
  },
  "installWatch.log.jump": { en: "Jump to latest", sk: "Prejsť na najnovšie", de: "Zum Neuesten springen" },
  "installWatch.log.autoScroll": { en: "Auto-scroll", sk: "Automatické posúvanie", de: "Automatisch scrollen" },
  "installWatch.log.count": {
    en: { one: "1 line", other: "{count} lines" },
    sk: { one: "{count} riadok", few: "{count} riadky", many: "{count} riadkov", other: "{count} riadkov" },
    de: { one: "1 Zeile", other: "{count} Zeilen" },
  },

  // ── Notices ───────────────────────────────────────────────────────────
  "installWatch.notice.networkWait": {
    en: "Waiting for the network. {secs}s",
    sk: "Čaká sa na sieť. {secs} s",
    de: "Warte auf das Netzwerk. {secs} s",
  },
  "installWatch.notice.noTpm": {
    en: "This box has no TPM, so disk encryption relies on the passphrase alone.",
    sk: "Toto zariadenie nemá TPM, takže šifrovanie disku stojí len na prístupovej fráze.",
    de: "Diese Box hat kein TPM, daher hängt die Datenträgerverschlüsselung allein an der Passphrase.",
  },
  "installWatch.notice.rebooting": {
    en: "Installation finished. The box is rebooting and will be reachable at http://{host}.local once it is up.",
    sk: "Inštalácia sa dokončila. Zariadenie sa reštartuje a po spustení bude dostupné na http://{host}.local.",
    de: "Die Installation ist fertig. Die Box startet neu und ist danach unter http://{host}.local erreichbar.",
  },
  "installWatch.notice.installed": {
    en: "Installation finished. The box is ready.",
    sk: "Inštalácia sa dokončila. Zariadenie je pripravené.",
    de: "Die Installation ist fertig. Die Box ist bereit.",
  },
  "installWatch.notice.failed": {
    en: "Installation failed",
    sk: "Inštalácia zlyhala",
    de: "Installation fehlgeschlagen",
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
