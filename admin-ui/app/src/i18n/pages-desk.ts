import { defineMessages } from "./define";

/* What the Overview's own blocks draw (src/home/blocks.tsx), by their names
 * in blocks.json, for the page editor. The rest are in pages.ts. */
export default defineMessages({
  "pages.block.Greeting": {
    en: "Good morning and the person's name, with the box's name and whether it is answering.",
    sk: "Dobré ráno a meno človeka, s názvom zariadenia a či odpovedá.",
    de: "Guten Morgen und der Name der Person, mit dem Namen der Box und ob sie antwortet.",
  },
  "pages.block.Setup": {
    en: "On a box nobody has finished setting up: the way to the setup. Shows nothing otherwise.",
    sk: "Na zariadení, ktoré ešte nikto nenastavil: cesta k nastaveniu. Inak nič.",
    de: "Auf einer Box, die noch niemand fertig eingerichtet hat: der Weg zur Einrichtung. Sonst nichts.",
  },
  "pages.block.RecentFiles": {
    en: "The files the person changed last in LosOS Cloud.",
    sk: "Súbory, ktoré človek naposledy zmenil v LosOS Cloud.",
    de: "Die Dateien, die die Person zuletzt in LosOS Cloud geändert hat.",
  },
  "pages.block.RecentFiles.count": {
    en: "How many rows to show, six unless set.",
    sk: "Koľko riadkov zobraziť, ak nie je nastavené, šesť.",
    de: "Wie viele Zeilen gezeigt werden, sechs, wenn nichts gesetzt ist.",
  },
  "pages.block.QuickMessage": {
    en: "A message to someone on this box, sent in LosOS Chat.",
    sk: "Správa niekomu na tomto zariadení, odoslaná v LosOS Chat.",
    de: "Eine Nachricht an jemanden auf dieser Box, gesendet in LosOS Chat.",
  },
  "pages.block.Repos": {
    en: "The person's repositories in LosOS Repos with pull requests open.",
    sk: "Repozitáre človeka v LosOS Repos s otvorenými pull requestmi.",
    de: "Die Repositorys der Person in LosOS Repos mit offenen Pull-Requests.",
  },
  "pages.block.Repos.count": {
    en: "How many rows to show, six unless set.",
    sk: "Koľko riadkov zobraziť, ak nie je nastavené, šesť.",
    de: "Wie viele Zeilen gezeigt werden, sechs, wenn nichts gesetzt ist.",
  },
  "pages.block.Boards": {
    en: "The open issues assigned to the person, by board.",
    sk: "Otvorené úlohy pridelené človeku, podľa nástenky.",
    de: "Die offenen Aufgaben, die der Person zugewiesen sind, nach Board.",
  },
  "pages.block.Boards.count": {
    en: "How many rows to show, six unless set.",
    sk: "Koľko riadkov zobraziť, ak nie je nastavené, šesť.",
    de: "Wie viele Zeilen gezeigt werden, sechs, wenn nichts gesetzt ist.",
  },
});
