import { defineMessages } from "./define";

/* The changed files of a pull request or a comparison (src/repos/diff/):
 * the tree beside them, the two views, and what is said of a file that has
 * no lines to show. */

export default defineMessages({
  "gitFiles.tree": { en: "Files", sk: "Súbory", de: "Dateien" },
  "gitFiles.filter": { en: "Find a file", sk: "Nájsť súbor", de: "Datei suchen" },
  "gitFiles.noMatch": { en: "No file has that name.", sk: "Žiadny súbor sa tak nevolá.", de: "Keine Datei heißt so." },
  "gitFiles.view": { en: "How to show the changes", sk: "Ako zobraziť zmeny", de: "Darstellung der Änderungen" },
  "gitFiles.unified": { en: "Unified", sk: "Pod sebou", de: "Untereinander" },
  "gitFiles.split": { en: "Split", sk: "Vedľa seba", de: "Nebeneinander" },
  "gitFiles.before": { en: "Before", sk: "Predtým", de: "Vorher" },
  "gitFiles.after": { en: "After", sk: "Potom", de: "Nachher" },
  "gitFiles.pictureFailed": {
    en: "This picture could not be loaded.",
    sk: "Tento obrázok sa nepodarilo načítať.",
    de: "Dieses Bild konnte nicht geladen werden.",
  },
  "gitFiles.renamedOnly": {
    en: "The file has a new name. Nothing in it changed.",
    sk: "Súbor má nový názov. Nič v ňom sa nezmenilo.",
    de: "Die Datei hat einen neuen Namen. Ihr Inhalt ist gleich geblieben.",
  },
  "gitFiles.executable": {
    en: "The file can now be run as a program.",
    sk: "Súbor sa teraz dá spustiť ako program.",
    de: "Die Datei lässt sich jetzt als Programm ausführen.",
  },
  "gitFiles.notExecutable": {
    en: "The file can no longer be run as a program.",
    sk: "Súbor sa už nedá spustiť ako program.",
    de: "Die Datei lässt sich nicht mehr als Programm ausführen.",
  },
  "gitFiles.empty": { en: "The file is empty.", sk: "Súbor je prázdny.", de: "Die Datei ist leer." },
  "gitFiles.binaryAdded": { en: "A binary file was added.", sk: "Pribudol binárny súbor.", de: "Eine Binärdatei ist dazugekommen." },
  "gitFiles.binaryDeleted": { en: "A binary file was deleted.", sk: "Binárny súbor bol zmazaný.", de: "Eine Binärdatei wurde gelöscht." },
});
