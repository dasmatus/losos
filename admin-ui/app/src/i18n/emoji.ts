import { defineMessages } from "./define";

/* The emoji picker (src/emoji/), shared by LosOS Chat and LosOS Office.
 * The emoji's own names come from Unicode's CLDR data, not from here. */
export default defineMessages({
  "emoji.open": { en: "Emoji", sk: "Emoji", de: "Emoji" },
  "emoji.picker": { en: "Pick an emoji", sk: "Vyberte emoji", de: "Emoji auswählen" },
  "emoji.react": { en: "More reactions", sk: "Ďalšie reakcie", de: "Weitere Reaktionen" },
  "emoji.search": { en: "Search emoji", sk: "Hľadať emoji", de: "Emoji suchen" },
  "emoji.loading": { en: "Loading emoji", sk: "Načítavajú sa emoji", de: "Emoji werden geladen" },
  "emoji.found": {
    en: { one: "{count} emoji found", other: "{count} emoji found" },
    sk: { one: "Nájdené {count} emoji", few: "Nájdené {count} emoji", many: "Nájdených {count} emoji", other: "Nájdených {count} emoji" },
    de: { one: "{count} Emoji gefunden", other: "{count} Emoji gefunden" },
  },
  "emoji.none": { en: "No emoji called “{query}”", sk: "Žiadne emoji s názvom „{query}“", de: "Kein Emoji namens „{query}“" },
  "emoji.categories": { en: "Categories", sk: "Kategórie", de: "Kategorien" },
  "emoji.tone": { en: "Skin tone", sk: "Farba pleti", de: "Hautfarbe" },
  "emoji.tone.0": { en: "Default", sk: "Predvolená", de: "Standard" },
  "emoji.tone.1": { en: "Light", sk: "Svetlá", de: "Hell" },
  "emoji.tone.2": { en: "Medium-light", sk: "Stredne svetlá", de: "Mittelhell" },
  "emoji.tone.3": { en: "Medium", sk: "Stredná", de: "Mittel" },
  "emoji.tone.4": { en: "Medium-dark", sk: "Stredne tmavá", de: "Mitteldunkel" },
  "emoji.tone.5": { en: "Dark", sk: "Tmavá", de: "Dunkel" },
  "emoji.group.recent": { en: "Recently used", sk: "Naposledy použité", de: "Zuletzt verwendet" },
  "emoji.group.0": { en: "Smileys and emotions", sk: "Smajlíky a emócie", de: "Smileys und Emotionen" },
  "emoji.group.1": { en: "People and body", sk: "Ľudia a telo", de: "Menschen und Körper" },
  "emoji.group.2": { en: "Animals and nature", sk: "Zvieratá a príroda", de: "Tiere und Natur" },
  "emoji.group.3": { en: "Food and drink", sk: "Jedlo a pitie", de: "Essen und Trinken" },
  "emoji.group.4": { en: "Travel and places", sk: "Cestovanie a miesta", de: "Reisen und Orte" },
  "emoji.group.5": { en: "Activities", sk: "Aktivity", de: "Aktivitäten" },
  "emoji.group.6": { en: "Objects", sk: "Predmety", de: "Objekte" },
  "emoji.group.7": { en: "Symbols", sk: "Symboly", de: "Symbole" },
  "emoji.group.8": { en: "Flags", sk: "Vlajky", de: "Flaggen" },
});
