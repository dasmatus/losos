import { defineMessages } from "./define";

/* The form that makes a tracker project, or a board: a project with no
 * repository behind it (src/repos/tracker/new-project.tsx). */

export default defineMessages({
  "tracker.project.new": { en: "New project", sk: "Nový projekt", de: "Neues Projekt" },
  "tracker.board.new": { en: "New board", sk: "Nová tabuľa", de: "Neues Board" },
  "tracker.board.make": { en: "Make the board", sk: "Vytvoriť tabuľu", de: "Board anlegen" },
  "tracker.board.prefer": { en: "Planning work on anything? Use Repo Issues instead", sk: "Plánujete akúkoľvek prácu? Použite radšej úlohy v Repos", de: "Plant ihr irgendeine Arbeit? Nehmt lieber die Issues in Repos" },
  "tracker.board.preferBody": {
    en: "Issues in a repository have a board too, and they link to its commits and pull requests.",
    sk: "Úlohy v repozitári majú tiež tabuľu a prepájajú sa s jeho commitmi a pull requestmi.",
    de: "Issues in einem Repository haben auch ein Board und verweisen auf seine Commits und Pull-Requests.",
  },
  "tracker.board.pickRepo": { en: "Pick a repository", sk: "Vybrať repozitár", de: "Repository wählen" },
  "tracker.board.newHint": {
    en: "A board of its own, with no repository behind it. Pick one only if commits there should link to its cards.",
    sk: "Samostatná tabuľa bez repozitára. Repozitár vyberte, len ak sa majú commity v ňom odkazovať na jej karty.",
    de: "Ein eigenes Board ohne Repository dahinter. Wähle eines nur, wenn Commits dort auf seine Karten verweisen sollen.",
  },
  "tracker.project.name": { en: "Name", sk: "Názov", de: "Name" },
  "tracker.project.key": { en: "Key", sk: "Kľúč", de: "Kürzel" },
  "tracker.project.keyHint": {
    en: "Its issues are numbered with it, as {example}.",
    sk: "Úlohy projektu sa ním číslujú, napríklad {example}.",
    de: "Seine Issues werden damit nummeriert, etwa {example}.",
  },
  "tracker.project.description": { en: "What it is about", sk: "O čom je", de: "Worum es geht" },
  "tracker.project.visibility": { en: "Who may see it", sk: "Kto ho vidí", de: "Wer es sieht" },
  "tracker.project.private": { en: "Its people", sk: "Jeho ľudia", de: "Seine Leute" },
  "tracker.project.internal": { en: "Everyone on the box", sk: "Každý na boxe", de: "Alle auf der Box" },
  "tracker.project.privateHint": {
    en: "You, the people you add and the people of its repository.",
    sk: "Vy, ľudia, ktorých pridáte, a ľudia jeho repozitára.",
    de: "Du, die Leute, die du hinzufügst, und die Leute seines Repositorys.",
  },
  "tracker.project.internalHint": {
    en: "Everyone signed in to this box may read and add issues.",
    sk: "Každý prihlásený na tomto boxe môže čítať a pridávať úlohy.",
    de: "Alle, die auf dieser Box angemeldet sind, können Issues lesen und anlegen.",
  },
  "tracker.project.repo": { en: "Repository", sk: "Repozitár", de: "Repository" },
  "tracker.project.noRepo": { en: "None", sk: "Žiadny", de: "Keins" },
  "tracker.project.repoHint": {
    en: "Commits and pull requests there that name an issue link to it.",
    sk: "Commity a pull requesty v ňom, ktoré spomenú úlohu, sa k nej pripoja.",
    de: "Commits und Pull-Requests dort, die ein Issue nennen, werden damit verknüpft.",
  },
  "tracker.project.make": { en: "Make the project", sk: "Vytvoriť projekt", de: "Projekt anlegen" },
  "tracker.project.made": { en: "{name} is ready, its issues are {key}.", sk: "{name} je pripravený, úlohy budú {key}.", de: "{name} ist bereit, seine Issues heißen {key}." },
});
