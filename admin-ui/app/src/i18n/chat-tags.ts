import { defineMessages } from "./define";

/* Tags made in LosOS Chat's "Message someone" picker (src/chat/person-tags.tsx).
 * A tag is the owner's own word for a person, kept in that person's card in
 * LosOS Contacts (CATEGORIES), so it follows them to the phone. Kept apart
 * from chat.ts: that module holds the conversation and thinking-trace strings.
 * The room list's switch for assistants and bots (chat/bot-filter.ts) is here too. */
export default defineMessages({
  "chat.tags.title": { en: "Tags for {name}", sk: "Značky pre {name}", de: "Tags für {name}" },
  "chat.tags.lead": {
    en: "Words you choose for this person. They are saved in your contacts and go with the card to your phone.",
    sk: "Slová, ktoré si pre tohto človeka vyberiete. Uložia sa do vašich kontaktov a prenesú sa s kartou do telefónu.",
    de: "Wörter, die du für diese Person wählst. Sie werden in deinen Kontakten gespeichert und mit der Karte auf dein Handy übertragen.",
  },
  "chat.tags.newContact": {
    en: "{name} is not in your contacts yet. Save a tag and they are added with it.",
    sk: "{name} zatiaľ nie je vo vašich kontaktoch. Uložte značku a pridá sa s ňou.",
    de: "{name} ist noch nicht in deinen Kontakten. Speichere einen Tag, dann wird die Person damit hinzugefügt.",
  },
  "chat.tags.remove": { en: "Remove {tag}", sk: "Odobrať {tag}", de: "{tag} entfernen" },
  "chat.tags.placeholder": {
    en: "Add a tag, like Family",
    sk: "Pridať značku, napríklad Rodina",
    de: "Tag hinzufügen, zum Beispiel Familie",
  },
  "chat.tags.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "chat.tags.save": { en: "Save tags", sk: "Uložiť značky", de: "Tags speichern" },
  "chat.list.showBots": { en: "Show assistants and bots", sk: "Zobraziť asistentov a botov", de: "Assistenten und Bots zeigen" },
  "chat.list.hideBots": { en: "Hide assistants and bots", sk: "Skryť asistentov a botov", de: "Assistenten und Bots ausblenden" },
});
