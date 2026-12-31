import { defineMessages } from "./define";

/* The switch for a language server's hints in changed code
 * (src/repos/hints/). */

export default defineMessages({
  "gitHints.show": { en: "Show hints", sk: "Zobraziť nápovedy", de: "Hinweise anzeigen" },
  "gitHints.about": {
    en: "Puts the name of each parameter in front of the value a call gives it. Your browser reads the whole repository for this, which takes a few hundred megabytes of memory.",
    sk: "Pred hodnotu vo volaní funkcie napíše názov parametra. Prehliadač na to prečíta celý repozitár a potrebuje niekoľko stoviek megabajtov pamäte.",
    de: "Schreibt vor jeden Wert in einem Aufruf den Namen des Parameters. Dein Browser liest dafür das ganze Repository und braucht einige Hundert Megabyte Speicher.",
  },
  "gitHints.busy": { en: "Reading the code.", sk: "Číta sa kód.", de: "Der Code wird gelesen." },
  "gitHints.notInstalled": {
    en: "The box could not get the language server for this code. Turn the switch off and on to try again.",
    sk: "Box nezískal jazykový server pre tento kód. Vypnite a zapnite prepínač a skúste to znova.",
    de: "Die Box konnte den Sprachserver für diesen Code nicht holen. Schalte aus und wieder ein, um es noch einmal zu versuchen.",
  },
  "gitHints.tooLarge": {
    en: "This repository has too much code for a browser to read.",
    sk: "Tento repozitár má na prehliadač príliš veľa kódu.",
    de: "Dieses Repository hat zu viel Code für einen Browser.",
  },
  "gitHints.noCode": {
    en: "The code of this commit could not be loaded.",
    sk: "Kód tohto commitu sa nepodarilo načítať.",
    de: "Der Code dieses Commits konnte nicht geladen werden.",
  },
  "gitHints.stopped": {
    en: "The language server stopped, so some files have no hints.",
    sk: "Jazykový server sa zastavil, preto niektoré súbory nemajú nápovedy.",
    de: "Der Sprachserver ist stehen geblieben, deshalb fehlen in einigen Dateien Hinweise.",
  },
});
