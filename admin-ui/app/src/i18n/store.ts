import { defineMessages } from "./define";

/* Shared keys for the app-store sections on the Apps pane (src/store/).
 * Keys are namespaced `store.…`; each section's own strings live in its
 * own module (store-mcps, store-services, store-skills, store-sharing).
 * Nothing names a container runtime, an orchestrator or any of their nouns.
 */
export default defineMessages({
  "store.title": { en: "App store", sk: "Obchod s aplikáciami", de: "App-Store" },

  /* The explicit scope marker shown on every section. */
  "store.scope.system": { en: "System", sk: "Systém", de: "System" },
  "store.scope.user": { en: "User", sk: "Používateľ", de: "Benutzer" },

  /* The category/scope switcher (src/store/category-switcher.tsx). */
  "store.categorySwitcher.label": {
    en: "Store category",
    sk: "Kategória obchodu",
    de: "Store-Kategorie",
  },

  /* Compact Apps page (src/store/shelf.tsx) and sidebar sub-items. */
  "store.view.all": { en: "All", sk: "Všetky", de: "Alle" },
  "store.view.installed": { en: "Installed", sk: "Nainštalované", de: "Installiert" },
  "store.view.mcp": { en: "MCP / assistants", sk: "MCP / asistenti", de: "MCP / Assistenten" },
  "store.view.services": { en: "System services", sk: "Systémové služby", de: "Systemdienste" },
  "store.view.automation": { en: "Automation", sk: "Automatizácia", de: "Automatisierung" },
  "store.view.files": { en: "Files", sk: "Súbory", de: "Dateien" },
  "store.view.media": { en: "Media", sk: "Médiá", de: "Medien" },
  "store.view.skills": { en: "Skills", sk: "Zručnosti", de: "Fähigkeiten" },
  "store.view.templates": { en: "Templates", sk: "Šablóny", de: "Vorlagen" },
  "store.view.sharing": { en: "Sharing", sk: "Zdieľanie", de: "Teilen" },
  "store.pills.label": { en: "App categories", sk: "Kategórie aplikácií", de: "App-Kategorien" },
  "store.pills.more": { en: "More", sk: "Ďalšie", de: "Mehr" },
  "store.search.label": { en: "Search apps", sk: "Hľadať aplikácie", de: "Apps suchen" },
  "store.search.placeholder": {
    en: "Search by name, description or publisher",
    sk: "Hľadať podľa názvu, popisu alebo vydavateľa",
    de: "Nach Name, Beschreibung oder Herausgeber suchen",
  },
  "store.connected": {
    en: { one: "{count} connected", other: "{count} connected" },
    sk: { one: "{count} pripojená", few: "{count} pripojené", other: "{count} pripojených" },
    de: { one: "{count} verbunden", other: "{count} verbunden" },
  },
  "store.recommended": { en: "Recommended for you", sk: "Odporúčané pre vás", de: "Empfohlen" },
  "store.viewAll": { en: "View all", sk: "Zobraziť všetky", de: "Alle anzeigen" },
  "store.install": { en: "Install", sk: "Inštalovať", de: "Installieren" },
  "store.connect": { en: "Connect", sk: "Pripojiť", de: "Verbinden" },
  "store.installed": { en: "Installed", sk: "Nainštalované", de: "Installiert" },
  "store.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "store.removing": { en: "Removing…", sk: "Odstraňuje sa…", de: "Wird entfernt…" },
  "store.installing": { en: "Installing…", sk: "Inštaluje sa…", de: "Wird installiert…" },
  "store.failed": {
    en: "The catalogue could not be loaded.",
    sk: "Katalóg sa nepodarilo načítať.",
    de: "Der Katalog konnte nicht geladen werden.",
  },
  "store.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
  "store.empty": {
    en: "Nothing matches this search.",
    sk: "Tomuto hľadaniu nič nezodpovedá.",
    de: "Nichts entspricht dieser Suche.",
  },
  "store.unverified": { en: "Not verified", sk: "Neoverené", de: "Nicht verifiziert" },
});
