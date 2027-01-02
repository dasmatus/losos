import { defineMessages } from "./define";

/* Settings › Mesh › This network (screens/settings/local-share.tsx): the
 * switch that runs hivemind and the Docker Swarm, and what turning it off
 * stops (local-share-off.tsx). */

export default defineMessages({
  "localShare.needsName": {
    en: "Give this box a name of its own in Network first. Every box starts as \"losos\", and the boxes of a network tell each other apart by name.",
    sk: "Najprv v Sieti dajte zariadeniu vlastný názov. Každé zariadenie začína ako „losos“ a zariadenia v sieti sa rozlišujú podľa názvu.",
    de: "Gib der Box zuerst unter Netzwerk einen eigenen Namen. Jede Box heißt anfangs „losos“, und die Boxen eines Netzwerks unterscheiden sich am Namen.",
  },
  "localShare.nameFirst": {
    en: "This box needs a name of its own first",
    sk: "Zariadenie najprv potrebuje vlastný názov",
    de: "Die Box braucht zuerst einen eigenen Namen",
  },
  "localShare.rename": { en: "Rename", sk: "Premenovať", de: "Umbenennen" },
  "localShare.off.title": {
    en: "Stop sharing with this network?",
    sk: "Prestať zdieľať s touto sieťou?",
    de: "Nicht mehr mit diesem Netzwerk teilen?",
  },
  "localShare.off.body": {
    en: "Hive and Docker Swarm stop on this box once you apply. Nothing is deleted, and both come back when you turn this on again.",
    sk: "Po použití zmien sa na tomto zariadení zastaví Úľ aj Docker Swarm. Nič sa nevymaže a oboje sa vráti, keď to znova zapnete.",
    de: "Schwarm und Docker Swarm hören auf dieser Box auf, sobald du die Änderungen anwendest. Nichts wird gelöscht, und beide kommen zurück, wenn du das wieder einschaltest.",
  },
  "localShare.off.swarmAlone": {
    en: "This box is the Swarm's only manager. The Swarm's services stop.",
    sk: "Toto zariadenie je jediným managerom Swarmu. Služby Swarmu sa zastavia.",
    de: "Diese Box ist der einzige Manager des Swarm. Die Dienste des Swarm hören auf.",
  },
  "localShare.off.swarmOthers": {
    en: "The Swarm's services move from this box to the others.",
    sk: "Služby Swarmu sa presunú z tohto zariadenia na ostatné.",
    de: "Die Dienste des Swarm ziehen von dieser Box auf die anderen um.",
  },
  "localShare.off.volumeGoesOn": {
    en: "Goes on without this box",
    sk: "Funguje ďalej aj bez tohto zariadenia",
    de: "Läuft ohne diese Box weiter",
  },
  "localShare.off.volumeWaits": {
    en: "Cannot be used until this is on again",
    sk: "Nebude sa dať používať, kým to znova nezapnete",
    de: "Nicht nutzbar, bis das wieder an ist",
  },
  "localShare.off.keep": { en: "Keep sharing", sk: "Zdieľať ďalej", de: "Weiter teilen" },
  "localShare.off.confirm": { en: "Stop sharing", sk: "Prestať zdieľať", de: "Nicht mehr teilen" },
});
