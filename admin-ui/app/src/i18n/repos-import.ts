import { defineMessages } from "./define";

/* Bringing repositories over from another forge (src/repos/import-*.tsx). */

export default defineMessages({
  "gitImport.open": { en: "Import from VCS", sk: "Importovať z VCS", de: "Aus VCS importieren" },
  "gitImport.address": { en: "Address", sk: "Adresa", de: "Adresse" },
  "gitImport.addressHint": {
    en: "A repository on GitHub, GitLab, Codeberg, Bitbucket or any other Git server. The address of a person, a group or an organisation lists all its repositories to choose from.",
    sk: "Repozitár na GitHube, GitLabe, Codebergu, Bitbuckete alebo inom Git serveri. Adresa človeka, skupiny alebo organizácie ukáže na výber všetky jej repozitáre.",
    de: "Ein Repository auf GitHub, GitLab, Codeberg, Bitbucket oder einem anderen Git-Server. Die Adresse einer Person, Gruppe oder Organisation zeigt alle ihre Repositories zur Auswahl.",
  },
  "gitImport.what": {
    en: "Brings the code, issues, pull requests, comments, labels and the checks of open pull requests, as far as the site has them. Authors and dates stay the same. A plain Git server hands over the code only. Nothing changes on the other site.",
    sk: "Prenesie kód, úlohy, pull requesty, komentáre, štítky a kontroly otvorených pull requestov, ak ich stránka má. Autori a dátumy zostanú rovnakí. Obyčajný Git server odovzdá len kód. Na druhej stránke sa nič nezmení.",
    de: "Holt Code, Issues, Pull-Requests, Kommentare, Labels und die Prüfungen offener Pull-Requests, soweit die Seite sie hat. Autoren und Daten bleiben gleich. Ein einfacher Git-Server gibt nur den Code her. Auf der anderen Seite ändert sich nichts.",
  },
  "gitImport.token": { en: "Token (optional)", sk: "Token (voliteľný)", de: "Token (optional)" },
  "gitImport.tokenHint": {
    en: "A private repository needs one. GitLab shows comments and checks only with a token (read_api and read_repository), and GitHub answers 60 questions an hour without one. If the site wants a name too, write name:token. The box forgets it when the import ends.",
    sk: "Potrebuje ho súkromný repozitár. GitLab ukáže komentáre a kontroly len s tokenom (read_api a read_repository) a GitHub bez neho odpovie na 60 otázok za hodinu. Ak stránka chce aj meno, napíšte meno:token. Box ho po importe zabudne.",
    de: "Ein privates Repository braucht einen. GitLab zeigt Kommentare und Prüfungen nur mit Token (read_api und read_repository), und GitHub beantwortet ohne ihn 60 Anfragen pro Stunde. Will die Seite auch einen Namen, schreibe Name:Token. Die Box vergisst ihn nach dem Import.",
  },
  "gitImport.name": { en: "Name here", sk: "Názov tu", de: "Name hier" },
  "gitImport.start": { en: "Import", sk: "Importovať", de: "Importieren" },
  "gitImport.theirs": { en: "Repositories of {source}", sk: "Repozitáre {source}", de: "Repositories von {source}" },
  "gitImport.none": { en: "There is no repository to import.", sk: "Nie je tu žiadny repozitár na import.", de: "Hier gibt es kein Repository zum Importieren." },
  "gitImport.all": { en: "All ({count})", sk: "Všetky ({count})", de: "Alle ({count})" },
  "gitImport.fork": { en: "Fork", sk: "Fork", de: "Fork" },
  "gitImport.taken": { en: "Name taken here", sk: "Názov je tu obsadený", de: "Name hier vergeben" },
  "gitImport.stayPrivate": {
    en: "Repositories that are private there stay private here.",
    sk: "Repozitáre, ktoré sú tam súkromné, zostanú súkromné aj tu.",
    de: "Repositories, die dort privat sind, bleiben hier privat.",
  },
  "gitImport.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "gitImport.startMany": {
    en: { one: "Import {count} repository", other: "Import {count} repositories" },
    sk: { one: "Importovať {count} repozitár", few: "Importovať {count} repozitáre", many: "Importovať {count} repozitárov", other: "Importovať {count} repozitárov" },
    de: { one: "{count} Repository importieren", other: "{count} Repositories importieren" },
  },
  "gitImport.started": {
    en: { one: "Importing {count} repository", other: "Importing {count} repositories" },
    sk: { one: "Importuje sa {count} repozitár", few: "Importujú sa {count} repozitáre", many: "Importuje sa {count} repozitárov", other: "Importuje sa {count} repozitárov" },
    de: { one: "{count} Repository wird importiert", other: "{count} Repositories werden importiert" },
  },
  "gitImport.left": { en: "{name} was left out: {why}", sk: "{name} sa vynechal: {why}", de: "{name} wurde ausgelassen: {why}" },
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
  "gitImport.trouble.missing": { en: "{site} no longer shows it.", sk: "{site} ho už neukazuje.", de: "{site} zeigt es nicht mehr." },
  "gitImport.trouble.token": { en: "{site} did not accept the token.", sk: "{site} token neprijal.", de: "{site} hat den Token nicht akzeptiert." },
  "gitImport.trouble.limit": {
    en: "{site} takes no more questions for now. With a token it takes more.",
    sk: "{site} teraz na ďalšie otázky neodpovie. S tokenom ich dovolí viac.",
    de: "{site} beantwortet vorerst keine Anfragen mehr. Mit einem Token sind es mehr.",
  },
  "gitImport.trouble.network": { en: "{site} did not answer.", sk: "{site} neodpovedá.", de: "{site} hat nicht geantwortet." },
  "gitImport.trouble.restart": { en: "The box restarted meanwhile.", sk: "Box sa medzitým reštartoval.", de: "Die Box wurde zwischendurch neu gestartet." },
  "gitImport.trouble.box": { en: "The box could not keep it. Its log says why.", sk: "Box ho nedokázal uložiť. Dôvod je v jeho zázname.", de: "Die Box konnte es nicht speichern. Der Grund steht in ihrem Protokoll." },
});
