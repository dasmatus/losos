import { defineMessages } from "./define";

/* Store: Skills (src/store/skills-page.tsx).
 *
 * A skill is prose an assistant carries: instructions it reads, never a tool
 * it runs. The copy below says so once, plainly, and never calls a skill a
 * tool. Nothing names a container runtime, an orchestrator or any of their
 * nouns. */
export default defineMessages({
  "storeSkills.intro": {
    en: "Skills are instructions an assistant carries. They are prose the assistant reads, not tools it runs.",
    sk: "Zručnosti sú pokyny, ktoré si asistent nesie. Je to text, ktorý asistent číta, nie nástroje, ktoré spúšťa.",
    de: "Fähigkeiten sind Anweisungen, die ein Assistent mitführt. Es ist Text, den der Assistent liest, keine Werkzeuge, die er ausführt.",
  },
  "storeSkills.add": { en: "Add repository", sk: "Pridať repozitár", de: "Repository hinzufügen" },
  "storeSkills.addConfirm": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "storeSkills.added": { en: "Repositories you added", sk: "Pridané repozitáre", de: "Hinzugefügte Repositories" },
  "storeSkills.full": {
    en: "That is as many as the box reads. Remove one to add another.",
    sk: "Viac ich box nečíta. Ak chcete pridať ďalší, jeden odstráňte.",
    de: "Mehr liest die Box nicht. Entferne eins, um ein anderes hinzuzufügen.",
  },

  /* Adding a repository. */
  "storeSkills.custom.hint": {
    en: "Use owner/repo, optionally a folder and a branch or tag.",
    sk: "Použite owner/repo, voliteľne priečinok a vetvu alebo značku.",
    de: "Verwende owner/repo, optional einen Ordner und einen Branch oder Tag.",
  },
  "storeSkills.custom.error.empty": {
    en: "Enter a repository.",
    sk: "Zadajte repozitár.",
    de: "Gib ein Repository ein.",
  },
  "storeSkills.custom.error.format": {
    en: "Use owner/repo, optionally a folder and a branch or tag.",
    sk: "Použite owner/repo, voliteľne priečinok a vetvu alebo značku.",
    de: "Verwende owner/repo, optional einen Ordner und einen Branch oder Tag.",
  },
  "storeSkills.custom.error.owner": {
    en: "The owner name is not valid.",
    sk: "Názov vlastníka nie je platný.",
    de: "Der Name des Eigentümers ist ungültig.",
  },
  "storeSkills.custom.error.repo": {
    en: "The repository name is not valid.",
    sk: "Názov repozitára nie je platný.",
    de: "Der Repository-Name ist ungültig.",
  },
  "storeSkills.custom.error.path": {
    en: "The folder path is not valid.",
    sk: "Cesta k priečinku nie je platná.",
    de: "Der Ordnerpfad ist ungültig.",
  },
  "storeSkills.custom.error.ref": {
    en: "The branch or tag is not valid.",
    sk: "Vetva alebo značka nie je platná.",
    de: "Branch oder Tag ist ungültig.",
  },
});
