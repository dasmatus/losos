import { defineMessages } from "./define";

/* Joining the mesh in three steps on a box that joined an edge gateway
 * (src/screens/settings/mesh-steps.tsx), and the gateway's offer to take all
 * its boxes into the mesh (src/manage/fleet/mesh-offer.tsx). */

export default defineMessages({
  "meshSteps.label": { en: "Joining the mesh", sk: "Pripojenie do meshu", de: "Dem Mesh beitreten" },
  "meshSteps.done": { en: "done", sk: "hotovo", de: "erledigt" },
  "meshSteps.now": { en: "do this now", sk: "toto je na rade", de: "das ist jetzt dran" },
  "meshSteps.later": { en: "later", sk: "neskôr", de: "später" },
  "meshSteps.connected": { en: "Connected to {name}", sk: "Pripojené k {name}", de: "Verbunden mit {name}" },
  "meshSteps.connected.text": {
    en: "{name} now sets this box's options.",
    sk: "Voľby tohto zariadenia teraz nastavuje {name}.",
    de: "{name} legt jetzt die Optionen dieser Box fest.",
  },
  "meshSteps.join": { en: "Join the mesh", sk: "Pripojiť do meshu", de: "Dem Mesh beitreten" },
  "meshSteps.join.text": {
    en: "This is one switch on {name}, for all its boxes.",
    sk: "Je to jeden prepínač na {name}, pre všetky jeho zariadenia.",
    de: "Das ist ein Schalter auf {name}, für alle seine Boxen.",
  },
  "meshSteps.join.open": {
    en: "Open the switch on {name}",
    sk: "Otvoriť prepínač na {name}",
    de: "Schalter auf {name} öffnen",
  },
  "meshSteps.name.text": {
    en: "Every box in the mesh needs its own name, and this one still has the name all boxes start with. Name it on {name} first.",
    sk: "Každé zariadenie v meshi potrebuje vlastný názov a toto má stále ten, s ktorým začínajú všetky. Najprv ho pomenujte na {name}.",
    de: "Jede Box im Mesh braucht einen eigenen Namen, und diese hat noch den, mit dem alle anfangen. Benenne sie zuerst auf {name}.",
  },
  "meshSteps.name.open": {
    en: "Name this box on {name}",
    sk: "Pomenovať zariadenie na {name}",
    de: "Box auf {name} benennen",
  },
  "meshSteps.joined": { en: "In the mesh", sk: "V meshi", de: "Im Mesh" },
  "meshSteps.joined.text": {
    en: "This box can share storage and spare computing time with the other boxes of {name}.",
    sk: "Toto zariadenie môže zdieľať úložisko a voľný výpočtový čas s ostatnými zariadeniami {name}.",
    de: "Diese Box kann Speicher und freie Rechenzeit mit den anderen Boxen von {name} teilen.",
  },
  "meshSteps.lend": {
    en: "Lend this box while you sleep",
    sk: "Požičiavať zariadenie, kým spíte",
    de: "Diese Box verleihen, während du schläfst",
  },
  "meshSteps.lend.later": {
    en: "Optional. Opens once the box is in the mesh.",
    sk: "Nepovinné. Sprístupní sa, keď bude zariadenie v meshi.",
    de: "Freiwillig. Geht, sobald die Box im Mesh ist.",
  },
  "meshSteps.lend.text": {
    en: "Optional. The other boxes may then use this one from {start} to {end}.",
    sk: "Nepovinné. Ostatné zariadenia potom môžu toto používať od {start} do {end}.",
    de: "Freiwillig. Die anderen Boxen dürfen diese dann von {start} bis {end} nutzen.",
  },
  "meshSteps.lending": {
    en: "Lending this box from {start} to {end}",
    sk: "Zariadenie sa požičiava od {start} do {end}",
    de: "Diese Box wird von {start} bis {end} verliehen",
  },
  "meshSteps.lending.open": {
    en: "Change the hours on {name}",
    sk: "Zmeniť hodiny na {name}",
    de: "Zeiten auf {name} ändern",
  },
  "meshSteps.details": {
    en: "Details: gateway, storage, containers",
    sk: "Podrobnosti: edge gateway, úložisko, kontajnery",
    de: "Details: Gateway, Speicher, Container",
  },
  "meshOffer.connected": { en: "{name} just connected.", sk: "Zariadenie {name} sa práve pripojilo.", de: "{name} ist neu verbunden." },
  "meshOffer.text": {
    en: {
      one: "Your box is not in a mesh yet, so it can't share storage or spare computing time.",
      other: "Your {count} boxes are not in a mesh yet, so they can't share storage or spare computing time.",
    },
    sk: {
      one: "Vaše zariadenie ešte nie je v meshi, takže nemôže zdieľať úložisko ani voľný výpočtový čas.",
      few: "Vaše {count} zariadenia ešte nie sú v meshi, takže nemôžu zdieľať úložisko ani voľný výpočtový čas.",
      many: "Vašich {count} zariadení ešte nie je v meshi, takže nemôžu zdieľať úložisko ani voľný výpočtový čas.",
      other: "Vašich {count} zariadení ešte nie je v meshi, takže nemôžu zdieľať úložisko ani voľný výpočtový čas.",
    },
    de: {
      one: "Deine Box ist noch in keinem Mesh, kann also weder Speicher noch freie Rechenzeit teilen.",
      other: "Deine {count} Boxen sind noch in keinem Mesh, können also weder Speicher noch freie Rechenzeit teilen.",
    },
  },
  "meshOffer.join": {
    en: { one: "Join the mesh", other: "Join the mesh with all {count}" },
    sk: {
      one: "Pripojiť do meshu",
      few: "Pripojiť do meshu všetky {count}",
      many: "Pripojiť do meshu všetkých {count}",
      other: "Pripojiť do meshu všetkých {count}",
    },
    de: { one: "Dem Mesh beitreten", other: "Mit allen {count} dem Mesh beitreten" },
  },
  "meshOffer.later": { en: "Not now", sk: "Teraz nie", de: "Nicht jetzt" },
  "meshOffer.nameFirst": {
    en: "{name} still has the name all boxes start with. Give it its own before it joins.",
    sk: "Zariadenie {name} má stále názov, s ktorým začínajú všetky zariadenia. Pred pripojením mu dajte vlastný.",
    de: "{name} hat noch den Namen, mit dem alle Boxen anfangen. Gib ihr vor dem Beitritt einen eigenen.",
  },
  "meshOffer.rename": { en: "Name {name}", sk: "Pomenovať {name}", de: "{name} benennen" },
});
