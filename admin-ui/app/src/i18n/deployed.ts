import { defineMessages } from "./define";

/* How the box's apps and the Store's services are doing (store/deployed-*.tsx,
 * the pins on the sidebar, the pages without a script). */
export default defineMessages({
  "deployed.title": { en: "Apps and services", sk: "Aplikácie a služby", de: "Apps und Dienste" },
  "deployed.hint": {
    en: "Each one opens on its own port of this box, on your local network only. Removing one keeps its data folder.",
    sk: "Každá sa otvára na vlastnom porte tohto zariadenia, len vo vašej lokálnej sieti. Odstránenie ponechá jej priečinok s dátami.",
    de: "Alles öffnet sich auf einem eigenen Port dieser Box, nur in deinem lokalen Netz. Beim Entfernen bleibt der Datenordner erhalten.",
  },
  "deployed.listFailed": {
    en: "The box could not say how its apps and services are doing: {message}",
    sk: "Zariadenie nevedelo povedať, ako sú na tom jeho aplikácie a služby: {message}",
    de: "Die Box konnte nicht sagen, wie es um ihre Apps und Dienste steht: {message}",
  },
  "deployed.state.preparing": { en: "Installing", sk: "Inštaluje sa", de: "Wird installiert" },
  "deployed.state.starting": { en: "Starting", sk: "Spúšťa sa", de: "Startet" },
  "deployed.state.running": { en: "Running", sk: "Beží", de: "Läuft" },
  "deployed.state.failed": { en: "Not working", sk: "Nefunguje", de: "Funktioniert nicht" },
  "deployed.state.stopped": { en: "Stopped", sk: "Zastavené", de: "Gestoppt" },
  "deployed.state.removing": { en: "Removing", sk: "Odstraňuje sa", de: "Wird entfernt" },
  "deployed.state.unknown": { en: "No answer", sk: "Bez odpovede", de: "Keine Antwort" },
  "deployed.state.gone": { en: "Not installed", sk: "Nie je nainštalované", de: "Nicht installiert" },
  "deployed.unknownWhy": {
    en: "The box could not ask whether it runs. It tries again by itself.",
    sk: "Zariadenie nevedelo zistiť, či beží. Skúsi to samo znova.",
    de: "Die Box konnte nicht feststellen, ob es läuft. Sie versucht es von selbst noch einmal.",
  },
  "deployed.openLabel": { en: "Open {name}", sk: "Otvoriť {name}", de: "{name} öffnen" },
  "deployed.removeLabel": { en: "Remove {name}", sk: "Odstrániť {name}", de: "{name} entfernen" },
});
