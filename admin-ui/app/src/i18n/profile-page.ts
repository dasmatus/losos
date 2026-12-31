import { defineMessages } from "./define";

/* A person's own profile page at /people/<name> (src/people/page/): the
 * accolades they write, a box of their own words, and arranging both. */

export default defineMessages({
  "profile.page.open": { en: "See the whole profile", sk: "Zobraziť celý profil", de: "Ganzes Profil ansehen" },
  "profile.page.yours": { en: "Your profile", sk: "Váš profil", de: "Dein Profil" },
  "profile.page.nobody": {
    en: "Nobody on this box is called {name}.",
    sk: "Nikto na tomto boxe sa nevolá {name}.",
    de: "Niemand auf dieser Box heißt {name}.",
  },
  "profile.page.failed": {
    en: "This profile could not be read.",
    sk: "Tento profil sa nepodarilo načítať.",
    de: "Dieses Profil ließ sich nicht laden.",
  },
  "profile.page.change": { en: "Arrange your page", sk: "Usporiadať stránku", de: "Seite gestalten" },
  "profile.page.done": { en: "Done", sk: "Hotovo", de: "Fertig" },
  "profile.page.save": { en: "Save", sk: "Uložiť", de: "Speichern" },
  "profile.page.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "profile.page.common": { en: "What you share", sk: "Čo máte spoločné", de: "Was ihr gemeinsam habt" },
  "profile.page.empty": {
    en: "Nothing on this page yet",
    sk: "Na tejto stránke zatiaľ nič nie je",
    de: "Auf dieser Seite ist noch nichts",
  },
  "profile.page.hidden": {
    en: "Parts your page does not show",
    sk: "Časti, ktoré vaša stránka nezobrazuje",
    de: "Teile, die deine Seite nicht zeigt",
  },
  "profile.page.arrange": { en: "Arrange {part}", sk: "Usporiadať: {part}", de: "{part} anordnen" },
  "profile.page.up": { en: "Move {part} up", sk: "Posunúť vyššie: {part}", de: "{part} nach oben" },
  "profile.page.down": { en: "Move {part} down", sk: "Posunúť nižšie: {part}", de: "{part} nach unten" },
  "profile.page.hide": { en: "Hide {part}", sk: "Skryť: {part}", de: "{part} ausblenden" },
  "profile.page.edit": { en: "Edit {part}", sk: "Upraviť: {part}", de: "{part} bearbeiten" },
  "profile.page.delete": { en: "Delete {part}", sk: "Odstrániť: {part}", de: "{part} löschen" },
  "profile.page.accolades": { en: "Accolades", sk: "Úspechy", de: "Auszeichnungen" },
  "profile.page.words": { en: "In a few words", sk: "Vlastnými slovami", de: "In eigenen Worten" },
  "profile.page.forum": { en: "Forum", sk: "Fórum", de: "Forum" },
  "profile.page.repos": { en: "Repositories", sk: "Repozitáre", de: "Repositories" },
  "profile.page.forum.none": {
    en: "Your topics and articles show up here once you write some.",
    sk: "Vaše témy a články sa tu ukážu, keď nejaké napíšete.",
    de: "Deine Themen und Artikel erscheinen hier, sobald du welche schreibst.",
  },
  "profile.page.repos.none": {
    en: "Your repositories show up here once you have some.",
    sk: "Vaše repozitáre sa tu ukážu, keď nejaké budete mať.",
    de: "Deine Repositories erscheinen hier, sobald du welche hast.",
  },
  "profile.page.accolade.none": {
    en: "Add something you are proud of, serious or silly.",
    sk: "Pridajte niečo, na čo ste hrdí, vážne aj pre zábavu.",
    de: "Füge etwas hinzu, worauf du stolz bist, ernst oder albern.",
  },
  "profile.page.accolade.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "profile.page.accolade.new": { en: "Add an accolade", sk: "Pridať úspech", de: "Auszeichnung hinzufügen" },
  "profile.page.accolade.change": { en: "Edit the accolade", sk: "Upraviť úspech", de: "Auszeichnung bearbeiten" },
  "profile.page.accolade.emblem": { en: "Pick an emoji", sk: "Vybrať emoji", de: "Emoji wählen" },
  "profile.page.accolade.what": { en: "What for", sk: "Za čo", de: "Wofür" },
  "profile.page.accolade.example": {
    en: "Survived the office printer",
    sk: "Prežitie kancelárskej tlačiarne",
    de: "Bürodrucker überlebt",
  },
  "profile.page.accolade.note": {
    en: "The story, if there is one",
    sk: "Príbeh, ak nejaký je",
    de: "Die Geschichte dazu, falls es eine gibt",
  },
  "profile.page.words.heading": { en: "Title", sk: "Nadpis", de: "Titel" },
  "profile.page.words.body": { en: "Text", sk: "Text", de: "Text" },
  "moderation.report.thing.accolades": { en: "Their accolades", sk: "Úspechy", de: "Auszeichnungen" },
});
