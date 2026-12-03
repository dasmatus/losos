import { defineMessages } from "./define";

/* Store: Skills section (src/store/skills-section.tsx). User scope.
 *
 * A skill is prose an assistant carries: instructions it reads, never a tool
 * it runs. The copy below says so once, plainly, and never calls a skill a
 * tool. Nothing names a container runtime, an orchestrator or any of their
 * nouns. */
export default defineMessages({
  "storeSkills.title": { en: "Skills", sk: "Zručnosti", de: "Fähigkeiten" },
  "storeSkills.intro": {
    en: "Skills are instructions an assistant carries. They are prose the assistant reads, not tools it runs.",
    sk: "Zručnosti sú pokyny, ktoré si asistent nesie. Je to text, ktorý asistent číta, nie nástroje, ktoré spúšťa.",
    de: "Fähigkeiten sind Anweisungen, die ein Assistent mitführt. Es ist Text, den der Assistent liest, keine Werkzeuge, die er ausführt.",
  },
  "storeSkills.notTool": {
    en: "Installing a skill adds instructions to one assistant. It does not give the assistant a new tool.",
    sk: "Inštalácia zručnosti pridá pokyny jednému asistentovi. Nedáva asistentovi nový nástroj.",
    de: "Eine Fähigkeit hinzuzufügen gibt einem Assistenten Anweisungen. Sie gibt ihm kein neues Werkzeug.",
  },

  /* Search and category filter. */
  "storeSkills.search.label": {
    en: "Search skills",
    sk: "Hľadať zručnosti",
    de: "Fähigkeiten suchen",
  },
  "storeSkills.search.placeholder": {
    en: "Search by skill, repository or description",
    sk: "Hľadať podľa zručnosti, repozitára alebo popisu",
    de: "Nach Fähigkeit, Repository oder Beschreibung suchen",
  },
  "storeSkills.category.label": {
    en: "Skill category",
    sk: "Kategória zručností",
    de: "Kategorie der Fähigkeit",
  },
  "storeSkills.category.all": { en: "All", sk: "Všetko", de: "Alle" },
  "storeSkills.category.engineering": { en: "Engineering", sk: "Inžinierstvo", de: "Technik" },
  "storeSkills.category.writing": { en: "Writing", sk: "Písanie", de: "Schreiben" },
  "storeSkills.category.research": { en: "Research", sk: "Výskum", de: "Recherche" },
  "storeSkills.category.productivity": { en: "Productivity", sk: "Produktivita", de: "Produktivität" },
  "storeSkills.category.design": { en: "Design", sk: "Dizajn", de: "Design" },
  "storeSkills.category.operations": { en: "Operations", sk: "Prevádzka", de: "Betrieb" },

  /* Repository groups. */
  "storeSkills.repo.verified": { en: "Verified", sk: "Overené", de: "Geprüft" },
  "storeSkills.repo.custom": { en: "Added by you", sk: "Pridané vami", de: "Von dir hinzugefügt" },
  "storeSkills.repo.count": {
    en: { one: "{count} skill", other: "{count} skills" },
    sk: {
      one: "{count} zručnosť",
      few: "{count} zručnosti",
      many: "{count} zručností",
      other: "{count} zručností",
    },
    de: { one: "{count} Fähigkeit", other: "{count} Fähigkeiten" },
  },

  /* Catalogue states. */
  "storeSkills.loading": {
    en: "Loading skills…",
    sk: "Načítavajú sa zručnosti…",
    de: "Fähigkeiten werden geladen…",
  },
  "storeSkills.failed": {
    en: "Skills could not be loaded.",
    sk: "Zručnosti sa nepodarilo načítať.",
    de: "Fähigkeiten konnten nicht geladen werden.",
  },
  "storeSkills.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
  "storeSkills.emptyTitle": {
    en: "No skills match",
    sk: "Žiadne zručnosti nezodpovedajú",
    de: "Keine Fähigkeiten passen",
  },
  "storeSkills.empty": {
    en: "Try another search or category.",
    sk: "Skúste iné hľadanie alebo kategóriu.",
    de: "Versuche eine andere Suche oder Kategorie.",
  },
  "storeSkills.emptyCatalogue": {
    en: "No skills are available yet.",
    sk: "Zatiaľ nie sú dostupné žiadne zručnosti.",
    de: "Es sind noch keine Fähigkeiten verfügbar.",
  },

  /* Choosing an assistant and installing. */
  "storeSkills.assistant.label": { en: "Assistant", sk: "Asistent", de: "Assistent" },
  "storeSkills.assistant.placeholder": {
    en: "Assistant slug",
    sk: "Identifikátor asistenta",
    de: "Kennung des Assistenten",
  },
  "storeSkills.install.title": {
    en: "Install selected",
    sk: "Nainštalovať vybrané",
    de: "Ausgewählte installieren",
  },
  "storeSkills.install.hint": {
    en: "Choose an assistant, then install the skills it should carry.",
    sk: "Vyberte asistenta a nainštalujte zručnosti, ktoré má niesť.",
    de: "Wähle einen Assistenten und installiere die Fähigkeiten, die er mitführen soll.",
  },
  "storeSkills.install.button": {
    en: "Install selected",
    sk: "Nainštalovať vybrané",
    de: "Ausgewählte installieren",
  },
  "storeSkills.install.installing": {
    en: "Installing…",
    sk: "Inštaluje sa…",
    de: "Wird installiert…",
  },
  "storeSkills.selected": {
    en: { one: "{count} selected", other: "{count} selected" },
    sk: {
      one: "{count} vybraná",
      few: "{count} vybrané",
      many: "{count} vybraných",
      other: "{count} vybraných",
    },
    de: { one: "{count} ausgewählt", other: "{count} ausgewählt" },
  },
  "storeSkills.install.none": {
    en: "Select at least one skill.",
    sk: "Vyberte aspoň jednu zručnosť.",
    de: "Wähle mindestens eine Fähigkeit.",
  },
  "storeSkills.install.needAssistant": {
    en: "Choose an assistant first.",
    sk: "Najprv vyberte asistenta.",
    de: "Wähle zuerst einen Assistenten.",
  },
  "storeSkills.install.success": {
    en: {
      one: "{count} skill installed to {assistant}.",
      other: "{count} skills installed to {assistant}.",
    },
    sk: {
      one: "{count} zručnosť nainštalovaná do {assistant}.",
      few: "{count} zručnosti nainštalované do {assistant}.",
      many: "{count} zručností nainštalovaných do {assistant}.",
      other: "{count} zručností nainštalovaných do {assistant}.",
    },
    de: {
      one: "{count} Fähigkeit zu {assistant} hinzugefügt.",
      other: "{count} Fähigkeiten zu {assistant} hinzugefügt.",
    },
  },
  "storeSkills.install.failed": {
    en: "Could not install the selected skills.",
    sk: "Vybrané zručnosti sa nepodarilo nainštalovať.",
    de: "Die ausgewählten Fähigkeiten konnten nicht installiert werden.",
  },

  /* Installed skills. */
  "storeSkills.installed.title": {
    en: "Installed skills",
    sk: "Nainštalované zručnosti",
    de: "Installierte Fähigkeiten",
  },
  "storeSkills.installed.caption": {
    en: "Skills are added to one assistant as instructions.",
    sk: "Zručnosti sa pridávajú jednému asistentovi ako pokyny.",
    de: "Fähigkeiten werden einem Assistenten als Anweisungen hinzugefügt.",
  },
  "storeSkills.installed.empty": {
    en: "No skills installed yet.",
    sk: "Zatiaľ nie sú nainštalované žiadne zručnosti.",
    de: "Noch keine Fähigkeiten installiert.",
  },
  "storeSkills.installed.loading": {
    en: "Loading installed skills…",
    sk: "Načítavajú sa nainštalované zručnosti…",
    de: "Installierte Fähigkeiten werden geladen…",
  },
  "storeSkills.installed.failed": {
    en: "Installed skills could not be loaded.",
    sk: "Nainštalované zručnosti sa nepodarilo načítať.",
    de: "Installierte Fähigkeiten konnten nicht geladen werden.",
  },
  "storeSkills.installed.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "storeSkills.installed.removing": {
    en: "Removing…",
    sk: "Odstraňuje sa…",
    de: "Wird entfernt…",
  },
  "storeSkills.installed.removed": {
    en: "{name} removed.",
    sk: "{name} bola odstránená.",
    de: "{name} wurde entfernt.",
  },
  "storeSkills.installed.removeFailed": {
    en: "Could not remove {name}.",
    sk: "Nepodarilo sa odstrániť {name}.",
    de: "{name} konnte nicht entfernt werden.",
  },
  "storeSkills.installed.forAssistant": {
    en: "For {assistant}",
    sk: "Pre {assistant}",
    de: "Für {assistant}",
  },

  /* Adding a repository. */
  "storeSkills.custom.title": {
    en: "Add a Git repository",
    sk: "Pridať Git repozitár",
    de: "Git-Repository hinzufügen",
  },
  "storeSkills.custom.label": { en: "Repository", sk: "Repozitár", de: "Repository" },
  "storeSkills.custom.placeholder": {
    en: "owner/repo, owner/repo/folder, or owner/repo#branch",
    sk: "owner/repo, owner/repo/priečinok alebo owner/repo#vetva",
    de: "owner/repo, owner/repo/ordner oder owner/repo#branch",
  },
  "storeSkills.custom.hint": {
    en: "Use owner/repo, optionally a folder and a branch or tag.",
    sk: "Použite owner/repo, voliteľne priečinok a vetvu alebo značku.",
    de: "Verwende owner/repo, optional einen Ordner und einen Branch oder Tag.",
  },
  "storeSkills.custom.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "storeSkills.custom.added": {
    en: "{source} added.",
    sk: "{source} bol pridaný.",
    de: "{source} wurde hinzugefügt.",
  },
  "storeSkills.custom.duplicate": {
    en: "{source} is already in the list.",
    sk: "{source} už je v zozname.",
    de: "{source} ist bereits in der Liste.",
  },
  "storeSkills.custom.error.empty": {
    en: "Enter a repository.",
    sk: "Zadajte repozitár.",
    de: "Gib ein Repository ein.",
  },
  "storeSkills.custom.error.format": {
    en: "Use owner/repo, optionally a folder and a branch or tag.",
    sk: "Použite owner/repo, voliteľne priečinok a vetvu alebo značku.",
    de: "Verwende owner/repo, optional einen Ordner und einen Branch oder Tag.",
  },
  "storeSkills.custom.error.owner": {
    en: "The owner name is not valid.",
    sk: "Názov vlastníka nie je platný.",
    de: "Der Name des Eigentümers ist ungültig.",
  },
  "storeSkills.custom.error.repo": {
    en: "The repository name is not valid.",
    sk: "Názov repozitára nie je platný.",
    de: "Der Repository-Name ist ungültig.",
  },
  "storeSkills.custom.error.path": {
    en: "The folder path is not valid.",
    sk: "Cesta k priečinku nie je platná.",
    de: "Der Ordnerpfad ist ungültig.",
  },
  "storeSkills.custom.error.ref": {
    en: "The branch or tag is not valid.",
    sk: "Vetva alebo značka nie je platná.",
    de: "Branch oder Tag ist ungültig.",
  },
  "storeSkills.custom.skillSummary": {
    en: "Skills from {source}.",
    sk: "Zručnosti z {source}.",
    de: "Fähigkeiten aus {source}.",
  },
});
