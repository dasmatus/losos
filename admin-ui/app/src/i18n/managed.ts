import { defineMessages } from "./define";
import fleet from "./fleet";
import gatewayAdmins from "./gateway-admins";
import newPcs from "./new-pcs";
import gatewayPeople from "./gateway-people";

/* A box that joined a local edge gateway (src/lib/managed.ts): the sidebar's
 * fold, the strip on each page the gateway sets, and the row on Mesh that
 * names the gateway and leaves it. */

const box = defineMessages({
  "managed.section": {
    en: "Managed by the edge",
    sk: "Spravuje edge gateway",
    de: "Vom Edge verwaltet",
  },
  "managed.strip": {
    en: "{name} sets the options on this page, the same way on all its boxes.",
    sk: "Voľby na tejto stránke nastavuje {name}, rovnako na všetkých svojich zariadeniach.",
    de: "{name} legt die Optionen auf dieser Seite fest, auf allen seinen Boxen gleich.",
  },
  "managed.strip.hint": {
    en: "They are read only here because this box joined the edge gateway. To set them on the box again, leave the gateway on the Mesh page.",
    sk: "Tu sa dajú iba čítať, lebo zariadenie je pripojené k edge gateway. Ak ich chcete znova nastavovať na zariadení, odpojte ho od edge gateway na stránke Mesh.",
    de: "Hier sind sie nur lesbar, weil diese Box dem Edge-Gateway beigetreten ist. Um sie wieder auf der Box festzulegen, verlasse das Gateway auf der Mesh-Seite.",
  },
  "managed.strip.change": {
    en: "Change on the gateway",
    sk: "Zmeniť na edge gateway",
    de: "Auf dem Gateway ändern",
  },
  "managed.text.refused": {
    en: "The edge gateway sets {names}. Change it there.",
    sk: "{names} nastavuje edge gateway. Zmeňte to tam.",
    de: "{names} legt das Edge-Gateway fest. Ändere es dort.",
  },
  "managed.joined.title": {
    en: "Edge gateway",
    sk: "Edge gateway",
    de: "Edge-Gateway",
  },
  "managed.joined.row": {
    en: "This box joined {name}",
    sk: "Zariadenie je pripojené k {name}",
    de: "Diese Box ist {name} beigetreten",
  },
  "managed.joined.hint": {
    en: "The gateway sets the options of all boxes that joined it, and a box that was off takes them when it is back. It cannot read files, passwords or recovery keys, and it cannot erase the box. After leaving, the box keeps the values it has.",
    sk: "Edge gateway nastavuje voľby všetkých pripojených zariadení a zariadenie, ktoré bolo vypnuté, ich prevezme po zapnutí. Nevie čítať súbory, heslá ani obnovovacie kľúče a nevie zariadenie vymazať. Po odpojení zostanú zariadeniu hodnoty, ktoré má.",
    de: "Das Gateway legt die Optionen aller beigetretenen Boxen fest, und eine Box, die aus war, übernimmt sie, sobald sie wieder da ist. Es kann keine Dateien, Passwörter oder Wiederherstellungsschlüssel lesen und die Box nicht löschen. Nach dem Verlassen behält die Box ihre Werte.",
  },
  "managed.joined.active": { en: "Managing", sk: "Spravuje", de: "Verwaltet" },
  "managed.joined.away": { en: "Not in reach", sk: "Nedostupný", de: "Nicht erreichbar" },
  "managed.joined.leave": { en: "Leave", sk: "Odpojiť", de: "Verlassen" },
  "managed.joined.left": {
    en: "This box left {name}",
    sk: "Zariadenie sa odpojilo od {name}",
    de: "Diese Box hat {name} verlassen",
  },
  "managed.joined.leaveFailed": {
    en: "Could not leave the edge gateway",
    sk: "Od edge gateway sa nepodarilo odpojiť",
    de: "Konnte das Edge-Gateway nicht verlassen",
  },
  "managed.connect.what": { en: "If you connect", sk: "Po pripojení", de: "Nach dem Verbinden" },
  "managed.connect.answer": {
    en: "This gateway sets this box's options",
    sk: "Voľby zariadenia nastavuje tento edge gateway",
    de: "Dieses Gateway legt die Optionen der Box fest",
  },
});

export default { ...box, ...fleet, ...gatewayAdmins, ...gatewayPeople, ...newPcs };
