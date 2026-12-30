import { defineMessages } from "./define";

/* Store: system services section (src/store/catalogue-page.tsx). System
 * scope; administrators only. A searchable catalogue of services that can be
 * added to this system, with a two-step install dialog and an installed list.
 * Nothing names a container runtime, an orchestrator or any of their nouns:
 * a service is a service; "release" is the name each installation gets. */
export default defineMessages({
  "storeServices.scopeHint": {
    en: "Administrators only. Installs apply to this whole system.",
    sk: "Iba pre správcov. Inštalácie sa vzťahujú na celý systém.",
    de: "Nur für Administratoren. Installationen gelten für das gesamte System.",
  },
  "storeServices.listFrom": {
    en: "Names and descriptions from awesome-selfhosted, CC BY-SA 3.0",
    sk: "Názvy a popisy z awesome-selfhosted, CC BY-SA 3.0",
    de: "Namen und Beschreibungen von awesome-selfhosted, CC BY-SA 3.0",
  },

  /* Two-step install dialog (style of screens/settings/install-dialog.tsx). */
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
});
