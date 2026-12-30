import { defineMessages } from "./define";

/* Where to get the LosOS app (src/components/get-app.tsx), on the box and on
 * the public site alike. */
export default defineMessages({
  "getApp.title": { en: "Get the LosOS app", sk: "Získajte aplikáciu LosOS", de: "Hol dir die LosOS-App" },
  "getApp.android": { en: "Android", sk: "Android", de: "Android" },
  "getApp.apple": { en: "iPhone and iPad", sk: "iPhone a iPad", de: "iPhone und iPad" },
  "getApp.linux": { en: "Linux", sk: "Linux", de: "Linux" },
  "getApp.computer": { en: "Windows and Mac", sk: "Windows a Mac", de: "Windows und Mac" },
  "getApp.fdroid": { en: "Add to F-Droid", sk: "Pridať do F-Droid", de: "Zu F-Droid hinzufügen" },
  "getApp.altstore": {
    en: "Add to AltStore Classic",
    sk: "Pridať do AltStore Classic",
    de: "Zu AltStore Classic hinzufügen",
  },
  "getApp.sidestore": { en: "Add to SideStore", sk: "Pridať do SideStore", de: "Zu SideStore hinzufügen" },
  "getApp.altstoreSite": { en: "Get AltStore", sk: "Získať AltStore", de: "AltStore holen" },
  "getApp.sidestoreSite": { en: "Get SideStore", sk: "Získať SideStore", de: "SideStore holen" },
  "getApp.pal.title": {
    en: "AltStore PAL is not supported",
    sk: "AltStore PAL nie je podporovaný",
    de: "AltStore PAL wird nicht unterstützt",
  },
  "getApp.pal.body": {
    en: "AltStore PAL installs only apps notarized by Apple, and the LosOS app is not. Every other AltStore works, and so does SideStore. In PAL, get AltStore Classic first and add LosOS there.",
    sk: "AltStore PAL inštaluje len aplikácie, ktoré notarizoval Apple, a aplikácia LosOS medzi ne nepatrí. Každý iný AltStore funguje, rovnako aj SideStore. Z PAL si najprv nainštalujte AltStore Classic a LosOS pridajte v ňom.",
    de: "AltStore PAL installiert nur von Apple notarisierte Apps, und die LosOS-App ist es nicht. Jeder andere AltStore funktioniert, SideStore ebenso. Installiere aus PAL zuerst AltStore Classic und füge LosOS dort hinzu.",
  },
  "getApp.flatpark": { en: "Open in FlatPark", sk: "Otvoriť vo FlatPark", de: "In FlatPark öffnen" },
  "getApp.flatpak": { en: "Add the Flatpak remote", sk: "Pridať zdroj Flatpak", de: "Flatpak-Quelle hinzufügen" },
  "getApp.windows": { en: "Download for Windows", sk: "Stiahnuť pre Windows", de: "Für Windows laden" },
  "getApp.mac": { en: "Download for Mac", sk: "Stiahnuť pre Mac", de: "Für Mac laden" },
});
