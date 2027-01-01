import { defineMessages } from "./define";

/* Whom a repository is shared with (src/repos/collaborators.tsx), and the
 * groups of faces on repositories and issues. */

export default defineMessages({
  "gitPeople.title": { en: "People", sk: "Ľudia", de: "Personen" },
  "gitPeople.why": {
    en: "Who else may work on this repository. People of the boxes paired with this one are offered too.",
    sk: "Kto ďalší môže na tomto repozitári pracovať. Ponúkajú sa aj ľudia z boxov spárovaných s týmto.",
    de: "Wer sonst an diesem Repository arbeiten darf. Auch Personen der mit dieser Box gekoppelten Boxen werden angeboten.",
  },
  "gitPeople.here": { en: "Works on this: {names}", sk: "Pracujú na tom: {names}", de: "Arbeiten daran: {names}" },
  "gitPeople.took": { en: "Took part: {names}", sk: "Zapojili sa: {names}", de: "Beteiligt: {names}" },
  "gitPeople.who": { en: "Add someone", sk: "Pridať niekoho", de: "Jemanden hinzufügen" },
  "gitPeople.may": { en: "They may", sk: "Môže", de: "Darf" },
  "gitPeople.mayOf": { en: "What {name} may do", sk: "Čo môže {name}", de: "Was {name} darf" },
  "gitPeople.read": { en: "Read", sk: "Čítať", de: "Lesen" },
  "gitPeople.write": { en: "Write", sk: "Zapisovať", de: "Schreiben" },
  "gitPeople.admin": { en: "Administer", sk: "Spravovať", de: "Verwalten" },
  "gitPeople.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "gitPeople.added": { en: "{name} added", sk: "{name} má prístup", de: "{name} hinzugefügt" },
  "gitPeople.remove": { en: "Remove {name}", sk: "Odobrať {name}", de: "{name} entfernen" },
  "gitPeople.unknown": {
    en: "Nobody here or on a paired box is called {name}.",
    sk: "Nikto tu ani na spárovanom boxe sa nevolá {name}.",
    de: "Niemand hier oder auf einer gekoppelten Box heißt {name}.",
  },
});
