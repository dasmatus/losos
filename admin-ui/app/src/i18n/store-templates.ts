import { defineMessages } from "./define";

/* Store: document templates (src/store/templates-section.tsx). LosOS Office
 * templates laid out after national standards, copied into LosOS Cloud. */
export default defineMessages({
  "storeTemplates.intro": {
    en: "Letters, academic papers, invoices and company letters laid out after national standards and laws. Installing one puts a copy in Templates in your LosOS Cloud, where LosOS Office opens it.",
    sk: "Listy, odborné práce, faktúry a obchodné listy firiem upravené podľa národných noriem a zákonov. Inštalácia uloží kópiu do priečinka Templates vo vašom LosOS Cloud, kde ju otvorí LosOS Office.",
    de: "Briefe, wissenschaftliche Arbeiten, Rechnungen und Geschäftsbriefe nach nationalen Normen und Gesetzen. Beim Installieren landet eine Kopie unter Templates in deiner LosOS Cloud, wo LosOS Office sie öffnet.",
  },
  "storeTemplates.title": { en: "Templates", sk: "Šablóny", de: "Vorlagen" },
  "storeTemplates.family.letters": {
    en: "Letters and applications",
    sk: "Listy a žiadosti",
    de: "Briefe und Anträge",
  },
  "storeTemplates.family.academic": {
    en: "Academic work",
    sk: "Odborné práce",
    de: "Wissenschaftliche Arbeiten",
  },
  "storeTemplates.family.company": {
    en: "For companies",
    sk: "Pre firmy",
    de: "Für Unternehmen",
  },
  "storeTemplates.loading": { en: "Loading templates", sk: "Načítavajú sa šablóny", de: "Vorlagen werden geladen" },
  "storeTemplates.failed": {
    en: "The templates could not be loaded: {reason}",
    sk: "Šablóny sa nepodarilo načítať: {reason}",
    de: "Die Vorlagen konnten nicht geladen werden: {reason}",
  },
  "storeTemplates.added": {
    en: "{name} is in your LosOS Cloud.",
    sk: "{name} je vo vašom LosOS Cloud.",
    de: "{name} liegt in deiner LosOS Cloud.",
  },
  "storeTemplates.kept": {
    en: "{name} was already in your LosOS Cloud, so your copy was kept.",
    sk: "{name} už vo vašom LosOS Cloud bola, preto zostala vaša kópia.",
    de: "{name} lag schon in deiner LosOS Cloud, deine Kopie bleibt erhalten.",
  },
  "storeTemplates.installFailed": {
    en: "The template could not be added: {reason}",
    sk: "Šablónu sa nepodarilo pridať: {reason}",
    de: "Die Vorlage konnte nicht hinzugefügt werden: {reason}",
  },
  "storeTemplates.open": { en: "Open folder", sk: "Otvoriť priečinok", de: "Ordner öffnen" },
});
