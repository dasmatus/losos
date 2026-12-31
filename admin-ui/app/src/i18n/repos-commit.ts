import { defineMessages } from "./define";

/* A commit's own page in LosOS Repos (src/repos/commit/). */

export default defineMessages({
  "gitCommit.none": {
    en: "There is no such commit in this repository.",
    sk: "V tomto repozitári taký commit nie je.",
    de: "Diesen Commit gibt es in diesem Repository nicht.",
  },
  "gitCommit.noChanges": { en: "This commit changes no files.", sk: "Tento commit nemení žiadne súbory.", de: "Dieser Commit ändert keine Dateien." },
  "gitCommit.files": { en: "Files at this commit", sk: "Súbory pri tomto commite", de: "Dateien bei diesem Commit" },
  "gitCommit.copy": { en: "Copy the commit id", sk: "Kopírovať id commitu", de: "Commit-Id kopieren" },
  "gitCommit.copied": { en: "Commit id copied", sk: "Id commitu skopírované", de: "Commit-Id kopiert" },
  "gitCommit.parents": {
    en: { one: "Parent", other: "Parents" },
    sk: { one: "Rodič", few: "Rodičia", many: "Rodičov", other: "Rodičov" },
    de: { one: "Vorgänger", other: "Vorgänger" },
  },
  "gitCommit.merge": {
    en: "This commit merges two branches. The changes below are against its first parent.",
    sk: "Tento commit zlučuje dve vetvy. Zmeny nižšie sú oproti jeho prvému rodičovi.",
    de: "Dieser Commit führt zwei Branches zusammen. Die Änderungen unten sind gegenüber dem ersten Vorgänger.",
  },
  "gitCommit.back": { en: "Go back to this commit", sk: "Vrátiť sa k tomuto commitu", de: "Zu diesem Commit zurückgehen" },
  "gitCommit.back.title": { en: "Take {branch} back to {sha}?", sk: "Vrátiť vetvu {branch} k {sha}?", de: "{branch} auf {sha} zurücksetzen?" },
  "gitCommit.back.how": {
    en: "A new commit on {branch} puts all files back to how they were at this commit.",
    sk: "Nový commit na vetve {branch} vráti všetky súbory do stavu, v akom boli pri tomto commite.",
    de: "Ein neuer Commit auf {branch} setzt alle Dateien auf den Stand dieses Commits zurück.",
  },
  "gitCommit.back.kept": {
    en: { one: "The later commit stays in the history.", other: "The {count} later commits stay in the history." },
    sk: {
      one: "Neskorší commit zostane v histórii.",
      few: "{count} neskoršie commity zostanú v histórii.",
      many: "{count} neskorších commitov zostane v histórii.",
      other: "{count} neskorších commitov zostane v histórii.",
    },
    de: { one: "Der spätere Commit bleibt im Verlauf.", other: "Die {count} späteren Commits bleiben im Verlauf." },
  },
  "gitCommit.back.go": { en: "Go back", sk: "Vrátiť sa", de: "Zurückgehen" },
  "gitCommit.back.done": { en: "{branch} is back at {sha}", sk: "Vetva {branch} je späť pri {sha}", de: "{branch} ist wieder auf dem Stand von {sha}" },
  "gitCommit.back.failed": { en: "The branch was not changed", sk: "Vetva sa nezmenila", de: "Der Branch wurde nicht geändert" },
});
