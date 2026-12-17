import { defineMessages } from "./define";

/* Numbered figures, tables and listings in LosOS Office's documents
 * (src/cloud/office/paper/figures.ts and numbering.ts). */
export default defineMessages({
  "paper.insert.figureBox": { en: "Numbered figure", sk: "Číslovaný obrázok", de: "Nummerierte Abbildung" },
  "paper.insert.ref": { en: "Cross-reference", sk: "Krížový odkaz", de: "Querverweis" },
  "paper.insert.lof": { en: "List of figures", sk: "Zoznam obrázkov", de: "Abbildungsverzeichnis" },
  "paper.insert.lot": { en: "List of tables", sk: "Zoznam tabuliek", de: "Tabellenverzeichnis" },
  "paper.field.id": { en: "Name for references", sk: "Názov pre odkazy", de: "Name für Verweise" },
  "paper.field.figureKind": { en: "Numbered as", sk: "Číslované ako", de: "Nummeriert als" },
  "paper.field.refTo": { en: "Points at", sk: "Odkazuje na", de: "Verweist auf" },
  "paper.figureKind.figure": { en: "Figure", sk: "Obrázok", de: "Abbildung" },
  "paper.figureKind.table": { en: "Table", sk: "Tabuľka", de: "Tabelle" },
  "paper.figureKind.listing": { en: "Listing", sk: "Výpis", de: "Listing" },
  "paper.view.caption": { en: "Caption", sk: "Popis", de: "Beschriftung" },
  "paper.view.lof.figure": { en: "List of figures", sk: "Zoznam obrázkov", de: "Abbildungsverzeichnis" },
  "paper.view.lof.table": { en: "List of tables", sk: "Zoznam tabuliek", de: "Tabellenverzeichnis" },
  "paper.view.lof.listing": { en: "List of listings", sk: "Zoznam výpisov", de: "Verzeichnis der Listings" },
  "paper.view.lof.empty.figure": {
    en: "Figures with a caption will be listed here",
    sk: "Tu sa zobrazia obrázky s popisom",
    de: "Hier erscheinen Abbildungen mit Beschriftung",
  },
  "paper.view.lof.empty.table": {
    en: "Tables with a caption will be listed here",
    sk: "Tu sa zobrazia tabuľky s popisom",
    de: "Hier erscheinen Tabellen mit Beschriftung",
  },
  "paper.view.lof.empty.listing": {
    en: "Listings with a caption will be listed here",
    sk: "Tu sa zobrazia výpisy s popisom",
    de: "Hier erscheinen Listings mit Beschriftung",
  },
});
