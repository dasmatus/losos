import { defineMessages } from "./define";

/* Storage › Combined storage (screens/settings/mesh-storage.tsx):
 * the storage the boxes have together, and the volumes on it. */

export default defineMessages({
  "meshStorage.title": { en: "Combined storage", sk: "Spoločné úložisko", de: "Gemeinsamer Speicher" },
  "meshStorage.caption": {
    en: "The storage this box has together with its paired boxes and those behind the same edge gateway. Services in the mesh keep their data here, in copies on several boxes.",
    sk: "Úložisko, ktoré má toto zariadenie spolu so spárovanými zariadeniami a so zariadeniami za rovnakou edge bránou. Služby v meshi si sem ukladajú dáta v kópiách na viacerých zariadeniach.",
    de: "Der Speicher, den diese Box zusammen mit ihren gekoppelten Boxen und denen hinter demselben Edge-Gateway hat. Dienste im Mesh legen ihre Daten hier ab, in Kopien auf mehreren Boxen.",
  },
  "meshStorage.sizes": { en: "{used} used · {free} free", sk: "{used} obsadené · {free} voľné", de: "{used} belegt · {free} frei" },
  "meshStorage.old": { en: "Not up to date", sk: "Neaktuálne", de: "Nicht aktuell" },
  "meshStorage.bar": {
    en: "{total} together: {used} used, {free} free",
    sk: "Spolu {total}: {used} obsadené, {free} voľné",
    de: "Zusammen {total}: {used} belegt, {free} frei",
  },
  "meshStorage.room": { en: "Room for new data", sk: "Miesto na nové dáta", de: "Platz für neue Daten" },
  "meshStorage.roomValue": {
    en: { one: "{room}, in {count} copy", other: "{room}, in {count} copies" },
    sk: { one: "{room}, v {count} kópii", few: "{room}, v {count} kópiách", many: "{room}, v {count} kópiách", other: "{room}, v {count} kópiách" },
    de: { one: "{room}, in {count} Kopie", other: "{room}, in {count} Kopien" },
  },
  "meshStorage.roomHint": {
    en: {
      one: "Only one box shares its storage, so data is kept once and is gone if that box is lost.",
      other: "Every piece of data is kept on {count} boxes, so less fits than the boxes have free.",
    },
    sk: {
      one: "Úložisko zdieľa len jedno zariadenie, takže dáta sú uložené raz a s ním sa aj stratia.",
      few: "Každý kúsok dát je na {count} zariadeniach, preto sa ich zmestí menej, než majú zariadenia voľné.",
      many: "Každý kúsok dát je na {count} zariadeniach, preto sa ich zmestí menej, než majú zariadenia voľné.",
      other: "Každý kúsok dát je na {count} zariadeniach, preto sa ich zmestí menej, než majú zariadenia voľné.",
    },
    de: {
      one: "Nur eine Box teilt ihren Speicher, also liegen Daten nur einmal vor und gehen mit ihr verloren.",
      other: "Alle Daten liegen auf {count} Boxen, daher passt weniger hinein, als die Boxen frei haben.",
    },
  },
  "meshStorage.noRoom": { en: "None right now", sk: "Teraz žiadne", de: "Gerade keiner" },
  "meshStorage.noRoomHint": {
    en: {
      one: "New data needs free space on this box.",
      other: "New data needs {count} boxes that answer, share their storage, are paired or behind the same edge gateway, and have space free.",
    },
    sk: {
      one: "Nové dáta potrebujú voľné miesto na tomto zariadení.",
      few: "Nové dáta potrebujú {count} zariadenia, ktoré odpovedajú, zdieľajú úložisko, sú spárované alebo za rovnakou edge bránou a majú voľné miesto.",
      many: "Nové dáta potrebujú {count} zariadenia, ktoré odpovedajú, zdieľajú úložisko, sú spárované alebo za rovnakou edge bránou a majú voľné miesto.",
      other: "Nové dáta potrebujú {count} zariadení, ktoré odpovedajú, zdieľajú úložisko, sú spárované alebo za rovnakou edge bránou a majú voľné miesto.",
    },
    de: {
      one: "Neue Daten brauchen freien Platz auf dieser Box.",
      other: "Neue Daten brauchen {count} Boxen, die antworten, ihren Speicher teilen, gekoppelt oder hinter demselben Edge-Gateway sind und Platz frei haben.",
    },
  },
  "meshStorage.thisBox": { en: "This box", sk: "Toto zariadenie", de: "Diese Box" },
  "meshStorage.box.sizes": { en: "{used} used · {free} free", sk: "{used} obsadené · {free} voľné", de: "{used} belegt · {free} frei" },
  "meshStorage.box.keeps": { en: "{used} used", sk: "{used} obsadené", de: "{used} belegt" },
  "meshStorage.box.off": { en: "Not answering", sk: "Neodpovedá", de: "Antwortet nicht" },
  "meshStorage.box.notSharing": { en: "Does not share", sk: "Nezdieľa", de: "Teilt nicht" },
  "meshStorage.volume.size": { en: "Up to {size}", sk: "Najviac {size}", de: "Bis zu {size}" },
  "meshStorage.volume.account": { en: "Account {account}", sk: "Účet {account}", de: "Konto {account}" },
  "meshStorage.volume.on": { en: "on {boxes}", sk: "na {boxes}", de: "auf {boxes}" },
  "meshStorage.volume.used": { en: "in use on {box}", sk: "používa ho {box}", de: "in Benutzung auf {box}" },
  "meshStorage.volume.copies": {
    en: { one: "{current} of {count} copy", other: "{current} of {count} copies" },
    sk: { one: "{current} z {count} kópie", few: "{current} z {count} kópií", many: "{current} z {count} kópií", other: "{current} z {count} kópií" },
    de: { one: "{current} von {count} Kopie", other: "{current} von {count} Kopien" },
  },
  "meshStorage.state.ready": {
    en: "Every copy has everything that was saved.",
    sk: "Každá kópia má všetko, čo bolo uložené.",
    de: "Jede Kopie hat alles, was gespeichert wurde.",
  },
  "meshStorage.state.degraded": {
    en: "Everything that was saved is there, and saving goes on. A copy that is behind catches up once its box is back and the volume is in use.",
    sk: "Všetko uložené je k dispozícii a ukladanie pokračuje. Kópia, ktorá zaostáva, to dobehne, keď sa jej zariadenie vráti a zväzok sa používa.",
    de: "Alles Gespeicherte ist da, und das Speichern geht weiter. Eine Kopie, die zurückliegt, holt auf, sobald ihre Box zurück ist und das Volume benutzt wird.",
  },
  "meshStorage.state.stalled": {
    en: "Too few copies can be reached. Saving waits until enough boxes are back.",
    sk: "Dostupných je príliš málo kópií. Ukladanie čaká, kým sa vráti dosť zariadení.",
    de: "Zu wenige Kopien sind erreichbar. Das Speichern wartet, bis genug Boxen zurück sind.",
  },
});
