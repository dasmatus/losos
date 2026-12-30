import { defineMessages } from "./define";

/* The settings an edge gateway keeps for all its boxes (src/manage/fleet/). */

export default defineMessages({
  "fleet.nav": { en: "Settings", sk: "Nastavenia", de: "Einstellungen" },
  "fleet.title": { en: "Settings for all boxes", sk: "Nastavenia pre všetky zariadenia", de: "Einstellungen für alle Boxen" },
  "fleet.titleCount": {
    en: { one: "Settings for {count} box", other: "Settings for all {count} boxes" },
    sk: {
      one: "Nastavenia pre {count} zariadenie",
      few: "Nastavenia pre všetky {count} zariadenia",
      many: "Nastavenia pre všetkých {count} zariadení",
      other: "Nastavenia pre všetkých {count} zariadení",
    },
    de: { one: "Einstellungen für {count} Box", other: "Einstellungen für alle {count} Boxen" },
  },
  "fleet.summary": {
    en: "What you set here every box takes, also one that is off now or joins later.",
    sk: "Čo tu nastavíte, prevezme každé zariadenie, aj to, ktoré je teraz vypnuté alebo sa pripojí neskôr.",
    de: "Was du hier festlegst, übernimmt jede Box, auch eine, die gerade aus ist oder später beitritt.",
  },
  "fleet.note": {
    en: "Each box rebuilds itself to take them on. It stays reachable while it works.",
    sk: "Každé zariadenie sa kvôli nim znovu zostaví. Počas toho zostane dostupné.",
    de: "Jede Box baut sich neu, um sie zu übernehmen. Sie bleibt dabei erreichbar.",
  },
  "fleet.boxNote": {
    en: "Only {name} takes them on. It rebuilds itself and stays reachable while it works.",
    sk: "Prevezme ich iba {name}. Znovu sa zostaví a počas toho zostane dostupné.",
    de: "Nur {name} übernimmt sie. Die Box baut sich neu und bleibt dabei erreichbar.",
  },
  "fleet.perBox": { en: "Set per box", sk: "Nastaviť pre zariadenie", de: "Pro Box festlegen" },
  "fleet.undecided": { en: "Not set here", sk: "Tu nenastavené", de: "Hier nicht festgelegt" },
  "fleet.mixed": { en: "Differs between boxes", sk: "Zariadenia sa líšia", de: "Je nach Box anders" },
  "fleet.release": { en: "Stop setting", sk: "Prestať nastavovať", de: "Nicht mehr festlegen" },
  "fleet.shared": { en: "Use the shared value", sk: "Použiť spoločnú hodnotu", de: "Gemeinsamen Wert nehmen" },
  "fleet.saved": { en: "Saved. The boxes are taking it on", sk: "Uložené. Zariadenia to preberajú", de: "Gespeichert. Die Boxen übernehmen es" },
  "fleet.saveFailed": { en: "Could not save the settings", sk: "Nastavenia sa nepodarilo uložiť", de: "Konnte die Einstellungen nicht speichern" },
  "fleet.failed": {
    en: "The settings did not load: {message}",
    sk: "Nastavenia sa nenačítali: {message}",
    de: "Die Einstellungen wurden nicht geladen: {message}",
  },
  "fleet.empty": {
    en: "No box has joined this edge gateway yet. Connect one on its Mesh page.",
    sk: "K tomuto edge gateway ešte nie je pripojené žiadne zariadenie. Pripojte ho na jeho stránke Mesh.",
    de: "Noch keine Box ist diesem Edge-Gateway beigetreten. Verbinde eine auf ihrer Mesh-Seite.",
  },
  "fleet.boxEmpty": {
    en: "This box has not answered yet, so its settings are not known.",
    sk: "Toto zariadenie ešte neodpovedalo, takže jeho nastavenia nie sú známe.",
    de: "Diese Box hat noch nicht geantwortet, daher sind ihre Einstellungen nicht bekannt.",
  },
  "fleet.state.inStep": { en: "Up to date", sk: "Aktuálne", de: "Aktuell" },
  "fleet.state.waiting": { en: "Taking the settings", sk: "Preberá nastavenia", de: "Übernimmt die Einstellungen" },
  "fleet.state.failed": { en: "Could not take the settings", sk: "Nastavenia neprevzalo", de: "Konnte die Einstellungen nicht übernehmen" },
  "fleet.state.offline": {
    en: "Offline, takes the settings when it is back",
    sk: "Nedostupné, nastavenia prevezme po návrate",
    de: "Offline, übernimmt die Einstellungen danach",
  },
  "fleet.boxOnly": { en: "This box only", sk: "Iba toto zariadenie", de: "Nur diese Box" },
});
