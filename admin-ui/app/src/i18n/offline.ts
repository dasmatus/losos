import { defineMessages } from "./define";

/* Offline mode and installing the web app (src/offline/). */
export default defineMessages({
  "offline.banner.title": { en: "Offline", sk: "Offline", de: "Offline" },
  "offline.banner.body": {
    en: "This box cannot be reached. Pages saved in this browser still open; changes are sent when it is back.",
    sk: "Toto zariadenie nie je dostupné. Stránky uložené v tomto prehliadači sa stále otvoria; zmeny sa odošlú, keď bude znova dostupné.",
    de: "Diese Box ist nicht erreichbar. In diesem Browser gespeicherte Seiten lassen sich weiterhin öffnen; Änderungen werden gesendet, sobald sie wieder erreichbar ist.",
  },
  "offline.banner.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },

  "offline.install.title": { en: "Install LosOS", sk: "Nainštalovať LosOS", de: "LosOS installieren" },
  "offline.install.body": {
    en: "Add the web app to this device, so it opens in its own window.",
    sk: "Pridajte si webovú aplikáciu do tohto zariadenia, aby sa otvárala vo vlastnom okne.",
    de: "Fügen Sie die Web-App zu diesem Gerät hinzu, damit sie sich in einem eigenen Fenster öffnet.",
  },
  "offline.install.ios": {
    en: "In Safari, tap Share, then Add to Home Screen.",
    sk: "V Safari ťuknite na Zdieľať a potom na Pridať na plochu.",
    de: "Tippen Sie in Safari auf Teilen und dann auf Zum Home-Bildschirm.",
  },
  "offline.install.tauri": {
    en: "The Tauri app is for those who also want sync while working.",
    sk: "Aplikácia Tauri je pre tých, ktorí chcú pri práci aj synchronizáciu.",
    de: "Die Tauri-App ist für alle, die beim Arbeiten auch synchronisieren möchten.",
  },
  "offline.install.action": { en: "Install", sk: "Nainštalovať", de: "Installieren" },
});
