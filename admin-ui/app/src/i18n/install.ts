import { defineMessages } from "./define";

/* Installing an app from the store (store/, values-form.tsx) and the list
 * of installed apps (pane-apps.tsx, installed-row.tsx). `notshared` and
 * `shared` are the names of the box's users and stay as they are in every
 * language. */
export default defineMessages({
  // ── A store row ──────────────────────────────────────────────────────
  "install.button": { en: "Install", sk: "Inštalovať", de: "Installieren" },
  "install.buttonLabel": {
    en: "Install {name}",
    sk: "Inštalovať {name}",
    de: "{name} installieren",
  },

  // ── The dialog: properties and user ─────────────────────────────────────
  "install.noProperties": {
    en: "This app has no properties to set.",
    sk: "Táto aplikácia nemá žiadne vlastnosti na nastavenie.",
    de: "Diese App hat keine Eigenschaften zum Einstellen.",
  },
  "install.findProperty": { en: "Find a property", sk: "Nájsť vlastnosť", de: "Eigenschaft suchen" },
  "install.noMatch": {
    en: "No property matches that.",
    sk: "Tomu nezodpovedá žiadna vlastnosť.",
    de: "Keine Eigenschaft passt dazu.",
  },
  "install.resetProperty": { en: "Reset", sk: "Obnoviť", de: "Zurücksetzen" },
  "install.notJson": {
    en: "This is not valid JSON, so it is not used.",
    sk: "Toto nie je platný JSON, takže sa nepoužije.",
    de: "Das ist kein gültiges JSON und wird deshalb nicht verwendet.",
  },
  "install.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },

  // ── The dialog: confirmation ────────────────────────────────────────────
  "install.sending": { en: "Sending", sk: "Odosiela sa", de: "Wird gesendet" },
  "install.failedFallback": {
    en: "The box did not say why.",
    sk: "Zariadenie neuviedlo prečo.",
    de: "Die Box hat keinen Grund genannt.",
  },

  // ── Installed apps ──────────────────────────────────────────────────────
  "install.installed": { en: "Installed apps", sk: "Nainštalované aplikácie", de: "Installierte Apps" },
  "install.installedCaption": {
    en: "Each app answers on its own port of this box, on your local network only. Removing one keeps its data folder.",
    sk: "Každá aplikácia odpovedá na vlastnom porte tohto zariadenia, len vo vašej lokálnej sieti. Odstránenie ponechá jej priečinok s dátami.",
    de: "Jede App antwortet auf einem eigenen Port dieser Box, nur in deinem lokalen Netz. Beim Entfernen bleibt ihr Datenordner erhalten.",
  },
  "install.madeHere": {
    en: "{title}, made for this box, runs as {user}",
    sk: "{title}, vytvorená pre toto zariadenie, beží ako {user}",
    de: "{title}, für diese Box gemacht, läuft als {user}",
  },
  "install.phase.installing": { en: "Installing", sk: "Inštaluje sa", de: "Wird installiert" },
  "install.phase.removing": { en: "Removing", sk: "Odstraňuje sa", de: "Wird entfernt" },
  "install.phase.running": { en: "Running", sk: "Beží", de: "Läuft" },
  "install.phase.failed": { en: "Did not start", sk: "Nespustila sa", de: "Nicht gestartet" },
  "install.noPort": {
    en: "Running, with no web page of its own.",
    sk: "Beží, bez vlastnej webovej stránky.",
    de: "Läuft, ohne eigene Webseite.",
  },
  "install.open": { en: "Open", sk: "Otvoriť", de: "Öffnen" },
  "install.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "install.listFailed": {
    en: "The box could not list its apps: {message}",
    sk: "Zariadenie nemohlo vypísať svoje aplikácie: {message}",
    de: "Die Box konnte ihre Apps nicht auflisten: {message}",
  },

  // ── Removing ────────────────────────────────────────────────────────────
  "install.removeTitle": {
    en: "Remove {name}?",
    sk: "Odstrániť {name}?",
    de: "{name} entfernen?",
  },
  "install.removeBody": {
    en: "The app stops and its port closes. Its data stays in {path}, so installing it again under the same name picks it up.",
    sk: "Aplikácia sa zastaví a jej port sa zatvorí. Jej dáta zostanú v {path}, takže opätovná inštalácia pod rovnakým názvom ich znova použije.",
    de: "Die App stoppt und ihr Port schließt sich. Ihre Daten bleiben in {path}, eine erneute Installation unter demselben Namen nimmt sie wieder auf.",
  },
  "install.removeConfirm": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "install.removeFailedTitle": {
    en: "The app was not removed",
    sk: "Aplikácia sa neodstránila",
    de: "Die App wurde nicht entfernt",
  },
});
