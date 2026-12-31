import { defineMessages } from "./define";

/* The Store (src/store/): what its pages share. Each kind of thing keeps
 * its own strings in its own module (store-mcps, store-services,
 * store-skills, store-templates, store-sharing). Nothing names a container
 * runtime, an orchestrator or any of their nouns. */
export default defineMessages({
  /* The pages, in the sidebar and as their titles. */
  "store.view.installed": { en: "Installed", sk: "Nainštalované", de: "Installiert" },
  "store.view.mcp": { en: "MCP / assistants", sk: "MCP / asistenti", de: "MCP / Assistenten" },
  "store.view.services": { en: "System services", sk: "Systémové služby", de: "Systemdienste" },
  "store.view.automation": { en: "Automation", sk: "Automatizácia", de: "Automatisierung" },
  "store.view.files": { en: "Files", sk: "Súbory", de: "Dateien" },
  "store.view.media": { en: "Media", sk: "Médiá", de: "Medien" },
  "store.view.skills": { en: "Skills", sk: "Zručnosti", de: "Fähigkeiten" },
  "store.view.templates": { en: "Templates", sk: "Šablóny", de: "Vorlagen" },
  "store.view.sharing": { en: "Sharing", sk: "Zdieľanie", de: "Teilen" },

  /* The parts of the first page. */
  "store.recommended": { en: "More for this box", sk: "Ďalšie pre tento box", de: "Mehr für diese Box" },
  "store.viewAll": { en: "View all", sk: "Zobraziť všetky", de: "Alle anzeigen" },
  "store.settings": { en: "Settings for everyone", sk: "Nastavenia pre všetkých", de: "Einstellungen für alle" },

  /* The columns. */
  "store.col.name": { en: "Name", sk: "Názov", de: "Name" },
  "store.col.description": { en: "Description", sk: "Popis", de: "Beschreibung" },
  "store.col.publisher": { en: "Publisher", sk: "Vydavateľ", de: "Herausgeber" },
  "store.col.author": { en: "Author", sk: "Autor", de: "Autor" },
  "store.col.repository": { en: "Repository", sk: "Repozitár", de: "Repository" },
  "store.col.country": { en: "Country", sk: "Krajina", de: "Land" },
  "store.col.kind": { en: "Kind", sk: "Druh", de: "Art" },
  "store.col.place": { en: "Where", sk: "Kde", de: "Wo" },
  "store.col.added": { en: "Added", sk: "Pridané", de: "Hinzugefügt" },
  "store.col.state": { en: "State", sk: "Stav", de: "Status" },
  "store.col.account": { en: "Runs as", sk: "Beží ako", de: "Läuft als" },
  "store.col.actions": { en: "Actions", sk: "Akcie", de: "Aktionen" },

  "store.kind.mcp": { en: "Add-on", sk: "Doplnok", de: "Add-on" },
  "store.kind.service": { en: "Service", sk: "Služba", de: "Dienst" },
  "store.kind.skill": { en: "Skill", sk: "Zručnosť", de: "Fähigkeit" },
  "store.kind.template": { en: "Template", sk: "Šablóna", de: "Vorlage" },
  "store.kind.config": { en: "Config", sk: "Konfigurácia", de: "Konfiguration" },
  "store.verified": { en: "Verified", sk: "Overené", de: "Verifiziert" },

  /* Installing and removing. */
  "store.install": { en: "Install", sk: "Inštalovať", de: "Installieren" },
  "store.installing": { en: "Installing…", sk: "Inštaluje sa…", de: "Wird installiert…" },
  "store.installLabel": { en: "Install {name}", sk: "Inštalovať {name}", de: "{name} installieren" },
  "store.installTitle": { en: "Install {name}", sk: "Inštalovať {name}", de: "{name} installieren" },
  "store.installedToast": { en: "{name} is installed", sk: "Nainštalované: {name}", de: "{name} ist installiert" },
  "store.installFailed": {
    en: "{name} could not be installed",
    sk: "Nepodarilo sa nainštalovať: {name}",
    de: "{name} konnte nicht installiert werden",
  },
  "store.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "store.removing": { en: "Removing…", sk: "Odstraňuje sa…", de: "Wird entfernt…" },
  "store.removeLabel": { en: "Remove {name}", sk: "Odstrániť {name}", de: "{name} entfernen" },
  "store.removed": { en: "{name} is removed", sk: "Odstránené: {name}", de: "{name} ist entfernt" },
  "store.removeFailed": {
    en: "{name} could not be removed",
    sk: "Nepodarilo sa odstrániť: {name}",
    de: "{name} konnte nicht entfernt werden",
  },
  "store.place.label": { en: "Add to", sk: "Pridať k", de: "Hinzufügen zu" },
  "store.place.everyone": { en: "Every assistant on this box", sk: "Všetci asistenti na tomto boxe", de: "Alle Assistenten auf dieser Box" },
  "store.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "store.close": { en: "Close", sk: "Zavrieť", de: "Schließen" },

  /* Loading, and what did not. */
  "store.loading": { en: "Loading", sk: "Načítava sa", de: "Wird geladen" },
  "store.reading": {
    en: "The box is still reading the lists. They appear here by themselves.",
    sk: "Zariadenie ešte číta zoznamy. Zobrazia sa tu samy.",
    de: "Die Box liest die Listen noch. Sie erscheinen hier von selbst.",
  },
  "store.failed": {
    en: "This page could not be loaded.",
    sk: "Túto stránku sa nepodarilo načítať.",
    de: "Diese Seite konnte nicht geladen werden.",
  },
  "store.unread": { en: "Did not load: {sources}", sk: "Nenačítalo sa: {sources}", de: "Nicht geladen: {sources}" },
  "store.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
  "store.nothing": { en: "Nothing here yet", sk: "Zatiaľ tu nič nie je", de: "Hier ist noch nichts" },
  "store.noneInstalled": { en: "Nothing installed yet", sk: "Zatiaľ nič nainštalované", de: "Noch nichts installiert" },
});
