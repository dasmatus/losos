import { defineMessages } from "./define";

/* Where to get the LosOS app (src/components/get-app.tsx), on the box and on
 * the public site alike. */
export default defineMessages({
  "getApp.title": { en: "Get the LosOS app", sk: "Získajte aplikáciu LosOS", de: "Hol dir die LosOS-App" },
  "getApp.android": { en: "Android", sk: "Android", de: "Android" },
  "getApp.apple": { en: "iPhone and iPad", sk: "iPhone a iPad", de: "iPhone und iPad" },
  "getApp.linux": { en: "Linux", sk: "Linux", de: "Linux" },
  "getApp.computer": { en: "Windows and Mac", sk: "Windows a Mac", de: "Windows und Mac" },
  "getApp.addTo": { en: "Add to", sk: "Pridať do", de: "Hinzufügen zu" },
  "getApp.altstore": {
    en: "Download on AltStore Classic",
    sk: "Stiahnuť v AltStore Classic",
    de: "In AltStore Classic laden",
  },
  "getApp.altstoreSite": { en: "Get AltStore", sk: "Získať AltStore", de: "AltStore holen" },
  "getApp.sidestoreSite": { en: "Get SideStore", sk: "Získať SideStore", de: "SideStore holen" },
  "getApp.pal.title": {
    en: "AltStore PAL is not supported",
    sk: "AltStore PAL nie je podporovaný",
    de: "AltStore PAL wird nicht unterstützt",
  },
  "getApp.pal.body": {
    en: "AltStore PAL only installs apps that Apple has notarized. The LosOS app isn't notarized, so PAL can't install it. In PAL, get AltStore Classic first and add LosOS there. Every other AltStore works, and so does SideStore.",
    sk: "AltStore PAL inštaluje len aplikácie, ktoré notarizoval Apple. Aplikáciu LosOS Apple nenotarizoval, preto ju PAL nenainštaluje. Z PAL si najprv nainštalujte AltStore Classic a LosOS pridajte v ňom. Každý iný AltStore funguje, rovnako aj SideStore.",
    de: "AltStore PAL installiert nur Apps, die Apple notarisiert hat. Die LosOS-App ist nicht notarisiert, deshalb kann PAL sie nicht installieren. Installiere aus PAL zuerst AltStore Classic und füge LosOS dort hinzu. Jeder andere AltStore funktioniert, SideStore ebenso.",
  },
  "getApp.flatpark": { en: "Get it on FlatPark", sk: "Získať na FlatParku", de: "Auf FlatPark holen" },
  "getApp.addThe": { en: "Add the", sk: "Pridať", de: "Hinzufügen:" },
  "getApp.flatpak": { en: "Flatpak remote", sk: "zdroj Flatpak", de: "Flatpak-Quelle" },
  "getApp.downloadFor": { en: "Download for", sk: "Stiahnuť pre", de: "Laden für" },
});
