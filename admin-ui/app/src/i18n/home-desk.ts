import { defineMessages } from "./define";

/* The Overview's greeting and its desk: recent files, a quick message,
 * repositories with pull requests open and the boards' issues
 * (src/home/). */
export default defineMessages({
  // ── Greeting ────────────────────────────────────────────────────────────
  "home.greeting.morning": { en: "Good morning", sk: "Dobré ráno", de: "Guten Morgen" },
  "home.greeting.afternoon": { en: "Good afternoon", sk: "Dobrý deň", de: "Guten Tag" },
  "home.greeting.evening": { en: "Good evening", sk: "Dobrý večer", de: "Guten Abend" },
  "home.greeting.hello": { en: "Hello", sk: "Ahoj", de: "Hallo" },
  "home.greeting.morning.named": { en: "Good morning, {name}", sk: "Dobré ráno, {name}", de: "Guten Morgen, {name}" },
  "home.greeting.afternoon.named": { en: "Good afternoon, {name}", sk: "Dobrý deň, {name}", de: "Guten Tag, {name}" },
  "home.greeting.evening.named": { en: "Good evening, {name}", sk: "Dobrý večer, {name}", de: "Guten Abend, {name}" },
  "home.greeting.hello.named": { en: "Hello, {name}", sk: "Ahoj, {name}", de: "Hallo, {name}" },
  "home.greeting.question": { en: "What will you do today?", sk: "Čo budete dnes robiť?", de: "Was machst du heute?" },

  // ── The desk ────────────────────────────────────────────────────────────
  "home.desk.label": { en: "Your things", sk: "Vaše veci", de: "Deine Sachen" },
  "home.desk.seeAll": { en: "See all", sk: "Zobraziť všetko", de: "Alle anzeigen" },

  "home.desk.files.title": { en: "Recent files", sk: "Nedávne súbory", de: "Zuletzt geändert" },
  "home.desk.files.about": {
    en: "The files you changed last in LosOS Cloud. Each opens in the app that edits it.",
    sk: "Súbory, ktoré ste naposledy zmenili v LosOS Cloud. Každý sa otvorí v aplikácii, ktorá ho upravuje.",
    de: "Die Dateien, die du zuletzt in LosOS Cloud geändert hast. Jede öffnet sich in der App, die sie bearbeitet.",
  },
  "home.desk.files.none": { en: "No files yet.", sk: "Zatiaľ žiadne súbory.", de: "Noch keine Dateien." },
  "home.desk.files.open": { en: "Open LosOS Cloud", sk: "Otvoriť LosOS Cloud", de: "LosOS Cloud öffnen" },

  "home.desk.message.title": { en: "Quick message", sk: "Rýchla správa", de: "Schnelle Nachricht" },
  "home.desk.message.about": {
    en: "Write to someone on this box. Send opens your chat with them in LosOS Chat and sends it, end-to-end encrypted.",
    sk: "Napíšte niekomu na tomto zariadení. Odoslať otvorí váš chat v LosOS Chat a správu pošle, šifrovanú end-to-end.",
    de: "Schreib jemandem auf dieser Box. Senden öffnet euren Chat in LosOS Chat und schickt die Nachricht Ende-zu-Ende-verschlüsselt.",
  },
  "home.desk.message.to": { en: "To", sk: "Komu", de: "An" },
  "home.desk.message.text": { en: "Message", sk: "Správa", de: "Nachricht" },
  "home.desk.message.placeholder": { en: "Write a message", sk: "Napíšte správu", de: "Schreib eine Nachricht" },
  "home.desk.message.send": { en: "Send", sk: "Odoslať", de: "Senden" },
  "home.desk.message.nobody": {
    en: "Nobody else is on this box yet.",
    sk: "Na tomto zariadení zatiaľ nie je nikto iný.",
    de: "Noch niemand sonst ist auf dieser Box.",
  },
  "home.desk.message.invite": { en: "Add someone", sk: "Pridať niekoho", de: "Jemanden hinzufügen" },

  "home.desk.repos.title": { en: "Pull requests open", sk: "Otvorené pull requesty", de: "Offene Pull-Requests" },
  "home.desk.repos.about": {
    en: "Your repositories in LosOS Repos that have pull requests open, the busiest first, with the newest one.",
    sk: "Vaše repozitáre v LosOS Repos s otvorenými pull requestmi, najrušnejšie prvé, s najnovším z nich.",
    de: "Deine Repositorys in LosOS Repos mit offenen Pull-Requests, die meistbeschäftigten zuerst, mit dem neuesten.",
  },
  "home.desk.repos.none": {
    en: "No pull requests open in your repositories.",
    sk: "Vo vašich repozitároch nie sú otvorené žiadne pull requesty.",
    de: "In deinen Repositorys sind keine Pull-Requests offen.",
  },
  "home.desk.repos.open": {
    en: { one: "{count} open", other: "{count} open" },
    sk: { one: "{count} otvorený", few: "{count} otvorené", many: "{count} otvorených", other: "{count} otvorených" },
    de: { one: "{count} offen", other: "{count} offen" },
  },

  "home.desk.boards.title": { en: "Assigned to you", sk: "Pridelené vám", de: "Dir zugewiesen" },
  "home.desk.boards.about": {
    en: "Open issues given to you on the boards in LosOS Repos, the most urgent first.",
    sk: "Otvorené úlohy pridelené vám na nástenkách v LosOS Repos, najnaliehavejšie prvé.",
    de: "Offene Aufgaben, die dir auf den Boards in LosOS Repos zugewiesen sind, die dringendsten zuerst.",
  },
  "home.desk.boards.none": {
    en: "Nothing is assigned to you.",
    sk: "Nič vám nie je pridelené.",
    de: "Dir ist nichts zugewiesen.",
  },
  "home.desk.boards.new": { en: "New issue", sk: "Nová úloha", de: "Neue Aufgabe" },
});
