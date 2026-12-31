import { defineMessages } from "./define";

/* Deleting a repository (src/repos/delete-repo.tsx). */

export default defineMessages({
  "gitDelete.title": { en: "Delete", sk: "Odstránenie", de: "Löschen" },
  "gitDelete.open": { en: "Delete this repository", sk: "Odstrániť tento repozitár", de: "Dieses Repository löschen" },
  "gitDelete.ask": { en: "Delete {repo}?", sk: "Odstrániť {repo}?", de: "{repo} löschen?" },
  "gitDelete.what": {
    en: "The code, pull requests, issues and wiki are deleted for everyone. You cannot undo this.",
    sk: "Kód, pull requesty, úlohy a wiki sa odstránia pre všetkých. Nedá sa to vrátiť späť.",
    de: "Code, Pull-Requests, Issues und Wiki werden für alle gelöscht. Das lässt sich nicht rückgängig machen.",
  },
  "gitDelete.type": { en: "Type {name} to confirm", sk: "Na potvrdenie napíš {name}", de: "Gib zur Bestätigung {name} ein" },
  "gitDelete.go": { en: "Delete", sk: "Odstrániť", de: "Löschen" },
  "gitDelete.done": { en: "{repo} deleted", sk: "Repozitár {repo} je odstránený", de: "{repo} gelöscht" },
});
