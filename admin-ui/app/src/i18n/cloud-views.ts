import { defineMessages } from "./define";

/* The heads of LosOS Cloud's places (src/cloud/view-header.tsx): the hint on
 * each title, the two buttons of the files bar and the columns of the lists. */
export default defineMessages({
  "cloud.new": { en: "New", sk: "Nové", de: "Neu" },
  "cloud.upload.more": { en: "More ways to upload", sk: "Ďalšie možnosti nahrávania", de: "Weitere Upload-Optionen" },
  "cloud.col.from": { en: "From", sk: "Od", de: "Von" },
  "cloud.col.shared": { en: "Shared", sk: "Zdieľané", de: "Geteilt" },
  "cloud.col.synced": { en: "Last synced", sk: "Naposledy synchronizované", de: "Zuletzt synchronisiert" },
  "cloud.view.files": {
    en: "The same folders your computers and phones sync.",
    sk: "Tie isté priečinky, ktoré synchronizujú vaše počítače a telefóny.",
    de: "Dieselben Ordner, die deine Computer und Handys synchronisieren.",
  },
  "cloud.view.search": {
    en: "Files and folders with these words in their name.",
    sk: "Súbory a priečinky, ktoré majú tieto slová v názve.",
    de: "Dateien und Ordner mit diesen Wörtern im Namen.",
  },
  "cloud.view.devices": {
    en: "The computers and phones that sync your files.",
    sk: "Počítače a telefóny, ktoré synchronizujú vaše súbory.",
    de: "Die Computer und Handys, die deine Dateien synchronisieren.",
  },
  "cloud.upload.asking": {
    en: { one: "{count} file needs an answer", other: "{count} files need an answer" },
    sk: { one: "{count} súbor čaká na odpoveď", few: "{count} súbory čakajú na odpoveď", many: "{count} súborov čaká na odpoveď", other: "{count} súborov čaká na odpoveď" },
    de: { one: "{count} Datei braucht eine Antwort", other: "{count} Dateien brauchen eine Antwort" },
  },
});
