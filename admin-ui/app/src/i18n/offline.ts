import { defineMessages } from "./define";

/* Offline mode and installing the web app (src/offline/). */
export default defineMessages({
  "offline.banner.title": { en: "Offline", sk: "Offline", de: "Offline" },
  "offline.banner.body": {
    en: "This box cannot be reached. Pages saved in this browser still open.",
    sk: "Toto zariadenie nie je dostupné. Stránky uložené v tomto prehliadači sa stále otvoria.",
    de: "Diese Box ist nicht erreichbar. In diesem Browser gespeicherte Seiten lassen sich weiterhin öffnen.",
  },
  "offline.banner.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },

  "offline.install.title": { en: "Install LosOS", sk: "Nainštalovať LosOS", de: "LosOS installieren" },
  "offline.install.body": {
    en: "Add the web app to this device, so it opens in its own window.",
    sk: "Pridajte si webovú aplikáciu do tohto zariadenia, aby sa otvárala vo vlastnom okne.",
    de: "Füge die Web-App zu diesem Gerät hinzu, damit sie sich in einem eigenen Fenster öffnet.",
  },
  "offline.install.ios": {
    en: "In Safari, tap Share, then Add to Home Screen.",
    sk: "V Safari ťuknite na Zdieľať a potom na Pridať na plochu.",
    de: "Tippe in Safari auf Teilen und dann auf Zum Home-Bildschirm.",
  },
  "offline.install.lososApp": {
    en: "The LosOS app is for anyone who also wants sync while working.",
    sk: "Aplikácia LosOS je pre tých, ktorí chcú pri práci aj synchronizáciu.",
    de: "Die LosOS-App ist für alle, die beim Arbeiten auch synchronisieren möchten.",
  },
  "offline.install.action": { en: "Install", sk: "Nainštalovať", de: "Installieren" },

  "offline.sync.synced": { en: "Synced", sk: "Synchronizované", de: "Synchronisiert" },
  "offline.sync.offline": { en: "Offline", sk: "Offline", de: "Offline" },
  "offline.sync.offlineWaiting": {
    en: {
      one: "Offline · {count} change waiting",
      other: "Offline · {count} changes waiting",
    },
    sk: {
      one: "Offline · {count} zmena čaká",
      few: "Offline · {count} zmeny čakajú",
      many: "Offline · {count} zmeny čakajú",
      other: "Offline · {count} zmien čaká",
    },
    de: { one: "Offline · {count} Änderung wartet", other: "Offline · {count} Änderungen warten" },
  },
  "offline.sync.waiting": {
    en: { one: "{count} change waiting", other: "{count} changes waiting" },
    sk: {
      one: "{count} zmena čaká",
      few: "{count} zmeny čakajú",
      many: "{count} zmeny čakajú",
      other: "{count} zmien čaká",
    },
    de: { one: "{count} Änderung wartet", other: "{count} Änderungen warten" },
  },
  "offline.sync.syncing": { en: "Sending changes…", sk: "Odosielajú sa zmeny…", de: "Änderungen werden gesendet…" },
  "offline.sync.conflict": {
    en: { one: "{count} conflict copy kept", other: "{count} conflict copies kept" },
    sk: {
      one: "{count} konfliktná kópia zachovaná",
      few: "{count} konfliktné kópie zachované",
      many: "{count} konfliktnej kópie zachovanej",
      other: "{count} konfliktných kópií zachovaných",
    },
    de: { one: "{count} Konfliktkopie aufgehoben", other: "{count} Konfliktkopien aufgehoben" },
  },
});
