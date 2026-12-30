import { defineMessages } from "./define";

/* Bringing a repository over from GitHub (src/repos/import-*.tsx). */

export default defineMessages({
  "gitImport.open": { en: "Import from GitHub", sk: "Importovať z GitHubu", de: "Von GitHub importieren" },
  "gitImport.address": { en: "Address on GitHub", sk: "Adresa na GitHube", de: "Adresse auf GitHub" },
  "gitImport.what": {
    en: "Brings the code, issues, pull requests, comments, labels and the checks of open pull requests. Numbers, authors and dates stay the same. GitHub is not changed.",
    sk: "Prenesie kód, úlohy, pull requesty, komentáre, štítky a kontroly otvorených pull requestov. Čísla, autori a dátumy zostanú rovnaké. Na GitHube sa nič nezmení.",
    de: "Holt Code, Issues, Pull-Requests, Kommentare, Labels und die Prüfungen offener Pull-Requests. Nummern, Autoren und Daten bleiben gleich. Auf GitHub ändert sich nichts.",
  },
  "gitImport.token": { en: "Token (optional)", sk: "Token (voliteľný)", de: "Token (optional)" },
  "gitImport.tokenHint": {
    en: "A private repository needs one, and so does a large one: without it GitHub answers 60 questions an hour. The box forgets it when the import ends.",
    sk: "Potrebuje ho súkromný aj veľký repozitár: bez neho GitHub odpovie na 60 otázok za hodinu. Box ho po importe zabudne.",
    de: "Ein privates Repository braucht einen, ein großes auch: Ohne ihn beantwortet GitHub 60 Anfragen pro Stunde. Die Box vergisst ihn nach dem Import.",
  },
  "gitImport.name": { en: "Name here", sk: "Názov tu", de: "Name hier" },
  "gitImport.start": { en: "Import", sk: "Importovať", de: "Importieren" },
  "gitImport.from": { en: "Importing {source}", sk: "Importuje sa {source}", de: "{source} wird importiert" },
  "gitImport.phase.waiting": { en: "Waiting for another import", sk: "Čaká sa na iný import", de: "Wartet auf einen anderen Import" },
  "gitImport.phase.code": { en: "Copying the code", sk: "Kopíruje sa kód", de: "Der Code wird kopiert" },
  "gitImport.phase.issues": { en: "Issues", sk: "Úlohy", de: "Issues" },
  "gitImport.phase.pulls": { en: "Pull requests", sk: "Pull requesty", de: "Pull-Requests" },
  "gitImport.phase.comments": { en: "Comments and reviews", sk: "Komentáre a review", de: "Kommentare und Reviews" },
  "gitImport.phase.checks": { en: "Checks", sk: "Kontroly", de: "Prüfungen" },
  "gitImport.count": { en: "{count} here so far", sk: "Zatiaľ tu: {count}", de: "Bisher hier: {count}" },
  "gitImport.stopped": { en: "The import of {source} stopped", sk: "Import {source} sa zastavil", de: "Der Import von {source} wurde angehalten" },
  "gitImport.again": {
    en: "Delete this repository in Settings and import it again.",
    sk: "Odstráňte tento repozitár v Nastaveniach a importujte ho znova.",
    de: "Lösche dieses Repository in den Einstellungen und importiere es erneut.",
  },
  "gitImport.trouble.missing": { en: "GitHub no longer shows it.", sk: "GitHub ho už neukazuje.", de: "GitHub zeigt es nicht mehr." },
  "gitImport.trouble.token": { en: "GitHub did not accept the token.", sk: "GitHub token neprijal.", de: "GitHub hat den Token nicht akzeptiert." },
  "gitImport.trouble.limit": {
    en: "GitHub takes no more questions for now. With a token it takes more.",
    sk: "GitHub teraz na ďalšie otázky neodpovie. S tokenom ich dovolí viac.",
    de: "GitHub beantwortet vorerst keine Anfragen mehr. Mit einem Token sind es mehr.",
  },
  "gitImport.trouble.network": { en: "GitHub did not answer.", sk: "GitHub neodpovedal.", de: "GitHub hat nicht geantwortet." },
  "gitImport.trouble.restart": { en: "The box restarted meanwhile.", sk: "Box sa medzitým reštartoval.", de: "Die Box wurde zwischendurch neu gestartet." },
  "gitImport.trouble.box": { en: "The box could not keep it. Its log says why.", sk: "Box ho nedokázal uložiť. Dôvod je v jeho zázname.", de: "Die Box konnte es nicht speichern. Der Grund steht in ihrem Protokoll." },
});
