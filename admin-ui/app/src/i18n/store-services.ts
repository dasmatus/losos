import { defineMessages } from "./define";

/* Store: system services section (src/store/services-section.tsx). System
 * scope; administrators only. A searchable catalogue of services that can be
 * added to this system, with a two-step install dialog and an installed list.
 * Nothing names a container runtime, an orchestrator or any of their nouns:
 * a service is a service; "release" is the name each installation gets. */
export default defineMessages({
  "storeServices.title": {
    en: "System services",
    sk: "Systémové služby",
    de: "Systemdienste",
  },
  "storeServices.scopeHint": {
    en: "Administrators only. Installs apply to this whole system.",
    sk: "Iba pre správcov. Inštalácie sa vzťahujú na celý systém.",
    de: "Nur für Administratoren. Installationen gelten für das gesamte System.",
  },

  /* One install = one service; each installation is its own independent record. */
  "storeServices.onePerService": {
    en: "One installation = one service. Each install creates exactly one separate service of its own; nothing is shared between installations.",
    sk: "Jedna inštalácia = jedna služba. Každá inštalácia vytvorí presne jednu samostatnú službu; medzi inštaláciami sa nič nezdieľa.",
    de: "Eine Installation = ein Dienst. Jede Installation erstellt genau einen eigenen, separaten Dienst; zwischen Installationen wird nichts geteilt.",
  },

  /* Search. */
  "storeServices.searchLabel": {
    en: "Search services",
    sk: "Hľadať služby",
    de: "Dienste suchen",
  },
  "storeServices.searchPlaceholder": {
    en: "Search by name, description or publisher",
    sk: "Hľadať podľa názvu, popisu alebo vydavateľa",
    de: "Nach Name, Beschreibung oder Herausgeber suchen",
  },

  /* Category filter (shared ToggleGroup). */
  "storeServices.categoriesLabel": {
    en: "Service category",
    sk: "Kategória služby",
    de: "Dienstkategorie",
  },
  "storeServices.category.all": { en: "All", sk: "Všetky", de: "Alle" },
  "storeServices.category.media": { en: "Media", sk: "Médiá", de: "Medien" },
  "storeServices.category.files": { en: "Files", sk: "Súbory", de: "Dateien" },
  "storeServices.category.automation": {
    en: "Automation",
    sk: "Automatizácia",
    de: "Automatisierung",
  },

  /* Facts shown per service. */
  "storeServices.publisher": {
    en: "Publisher",
    sk: "Vydavateľ",
    de: "Herausgeber",
  },
  "storeServices.category": {
    en: "Category",
    sk: "Kategória",
    de: "Kategorie",
  },
  "storeServices.verified": {
    en: "Verified",
    sk: "Overené",
    de: "Verifiziert",
  },
  "storeServices.unverified": {
    en: "Not verified",
    sk: "Neoverené",
    de: "Nicht verifiziert",
  },

  /* Catalogue states (mirrors Your apps). */
  "storeServices.loading": {
    en: "Loading services…",
    sk: "Načítavajú sa služby…",
    de: "Dienste werden geladen…",
  },
  "storeServices.emptyTitle": {
    en: "No services yet",
    sk: "Zatiaľ žiadne služby",
    de: "Noch keine Dienste",
  },
  "storeServices.empty": {
    en: "Nothing in the catalogue matches. Check back later or clear the filters.",
    sk: "V katalógu nič nezodpovedá. Skúste neskôr alebo zrušte filtre.",
    de: "Nichts im Katalog entspricht. Schau später noch einmal vorbei oder setze die Filter zurück.",
  },
  "storeServices.noMatches": {
    en: "No services match your search and filters.",
    sk: "Žiadne služby nezodpovedajú vyhľadávaniu a filtrom.",
    de: "Keine Dienste entsprechen deiner Suche und den Filtern.",
  },
  "storeServices.listFailed": {
    en: "The service catalogue could not be loaded.",
    sk: "Katalóg služieb sa nepodarilo načítať.",
    de: "Der Dienstkatalog konnte nicht geladen werden.",
  },
  "storeServices.retry": {
    en: "Retry",
    sk: "Skúsiť znova",
    de: "Erneut versuchen",
  },

  /* Install action. */
  "storeServices.install": {
    en: "Install",
    sk: "Inštalovať",
    de: "Installieren",
  },
  "storeServices.installedToast": {
    en: "{name} installed",
    sk: "{name} nainštalované",
    de: "{name} installiert",
  },
  "storeServices.installFailed": {
    en: "The service could not be installed.",
    sk: "Službu sa nepodarilo nainštalovať.",
    de: "Der Dienst konnte nicht installiert werden.",
  },

  /* Two-step install dialog (style of screens/settings/install-dialog.tsx). */
  "storeServices.install.title": {
    en: "Install {name}",
    sk: "Inštalovať {name}",
    de: "{name} installieren",
  },
  "storeServices.install.byline": {
    en: "Published by {publisher}. One installation adds one separate service named below.",
    sk: "Vydavateľ: {publisher}. Jedna inštalácia pridá jednu samostatnú službu s názvom nižšie.",
    de: "Herausgeber: {publisher}. Eine Installation fügt einen eigenen Dienst mit dem unten genannten Namen hinzu.",
  },
  "storeServices.install.name": {
    en: "Name for this service",
    sk: "Názov tejto služby",
    de: "Name für diesen Dienst",
  },
  "storeServices.install.nameHint": {
    en: "Lowercase letters, digits and dashes; start with a letter; up to 40 characters. Used as this service's own name.",
    sk: "Malé písmená, číslice a pomlčky; začnite písmenom; najviac 40 znakov. Použije sa ako vlastný názov tejto služby.",
    de: "Kleinbuchstaben, Ziffern und Bindestriche; beginnt mit einem Buchstaben; bis zu 40 Zeichen. Wird als eigener Name dieses Dienstes verwendet.",
  },
  "storeServices.install.nameInvalid": {
    en: "Not a valid name. Use lowercase letters, digits and dashes; start with a letter; no trailing dash; up to 40 characters.",
    sk: "Neplatný názov. Použite malé písmená, číslice a pomlčky; začnite písmenom; bez končiacej pomlčky; najviac 40 znakov.",
    de: "Ungültiger Name. Kleinbuchstaben, Ziffern und Bindestriche; beginnt mit einem Buchstaben; kein abschließender Bindestrich; bis zu 40 Zeichen.",
  },

  /* Simple configuration form (patterns from screens/settings/values-form). */
  "storeServices.install.configuration": {
    en: "Configuration",
    sk: "Konfigurácia",
    de: "Konfiguration",
  },
  "storeServices.install.configurationCaption": {
    en: "Optional settings for this one service. Keys are passed to this service only.",
    sk: "Voliteľné nastavenia pre túto jednu službu. Kľúče sa odovzdajú iba tejto službe.",
    de: "Optionale Einstellungen nur für diesen einen Dienst. Schlüssel werden nur an diesen Dienst übergeben.",
  },
  "storeServices.install.key": {
    en: "Setting",
    sk: "Nastavenie",
    de: "Einstellung",
  },
  "storeServices.install.value": { en: "Value", sk: "Hodnota", de: "Wert" },
  "storeServices.install.addField": {
    en: "Add setting",
    sk: "Pridať nastavenie",
    de: "Einstellung hinzufügen",
  },
  "storeServices.install.removeField": {
    en: "Remove setting",
    sk: "Odstrániť nastavenie",
    de: "Einstellung entfernen",
  },
  "storeServices.install.noConfig": {
    en: "No extra settings. This service installs with its own defaults.",
    sk: "Žiadne ďalšie nastavenia. Služba sa nainštaluje so svojimi predvolenými hodnotami.",
    de: "Keine weiteren Einstellungen. Der Dienst wird mit seinen eigenen Standardwerten installiert.",
  },

  /* Step 2: confirmation. */
  "storeServices.install.continue": {
    en: "Continue",
    sk: "Pokračovať",
    de: "Weiter",
  },
  "storeServices.install.confirmTitle": {
    en: "Install one service: {name}",
    sk: "Nainštalovať jednu službu: {name}",
    de: "Einen Dienst installieren: {name}",
  },
  "storeServices.install.confirmBody": {
    en: "This creates one new service named {name}, separate from every other installation. Published by {publisher}.",
    sk: "Týmto sa vytvorí jedna nová služba s názvom {name}, oddelená od každej inej inštalácie. Vydavateľ: {publisher}.",
    de: "Dies erstellt einen neuen Dienst namens {name}, getrennt von jeder anderen Installation. Herausgeber: {publisher}.",
  },
  "storeServices.install.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "storeServices.install.cancel": {
    en: "Cancel",
    sk: "Zrušiť",
    de: "Abbrechen",
  },
  "storeServices.install.confirm": {
    en: "Install",
    sk: "Inštalovať",
    de: "Installieren",
  },
  "storeServices.install.sending": {
    en: "Installing…",
    sk: "Inštaluje sa…",
    de: "Wird installiert…",
  },

  /* Installed list. */
  "storeServices.installedTitle": {
    en: "Installed services",
    sk: "Nainštalované služby",
    de: "Installierte Dienste",
  },
  "storeServices.installedEmpty": {
    en: "No services installed yet. Install one from the catalogue above.",
    sk: "Zatiaľ žiadne nainštalované služby. Nainštalujte niektorú z katalógu vyššie.",
    de: "Noch keine Dienste installiert. Installiere einen aus dem Katalog oben.",
  },
  "storeServices.installedLoading": {
    en: "Loading installed services…",
    sk: "Načítavajú sa nainštalované služby…",
    de: "Installierte Dienste werden geladen…",
  },
  "storeServices.installedFailed": {
    en: "The installed list could not be loaded.",
    sk: "Zoznam nainštalovaných služieb sa nepodarilo načítať.",
    de: "Die Liste der installierten Dienste konnte nicht geladen werden.",
  },
  "storeServices.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "storeServices.removedToast": {
    en: "{name} removed",
    sk: "{name} odstránené",
    de: "{name} entfernt",
  },
  "storeServices.removeFailed": {
    en: "The service could not be removed.",
    sk: "Službu sa nepodarilo odstrániť.",
    de: "Der Dienst konnte nicht entfernt werden.",
  },
});
