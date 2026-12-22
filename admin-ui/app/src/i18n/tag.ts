import { defineMessages } from "./define";

/* Assistants (src/screens/settings/pane-tag.tsx, src/chat/): the assistants people
 * tag in LosOS Chat, the skills anyone makes, and the shared Git visibility
 * that decides what an assistant may read. Visibility words come from git.ts.
 * Message keys stay tag.* / tag.bots.* so callers need not change. */
export default defineMessages({
  "tag.loading": {
    en: "Reading assistants",
    sk: "Načítavajú sa asistenti",
    de: "Assistenten werden gelesen",
  },
  "tag.failed": {
    en: "The assistants could not be read just now",
    sk: "Asistentov sa teraz nepodarilo prečítať",
    de: "Die Assistenten konnten gerade nicht gelesen werden",
  },
  "tag.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },

  "tag.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "tag.delete": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },

  "tag.clearance.title": {
    en: "Your own clearance",
    sk: "Vaše vlastné oprávnenie",
    de: "Deine eigene Freigabe",
  },
  "tag.clearance.summary": {
    en: "What the assistants read as you, including the companion in your AI tools. Private is your own data and assistants, internal is this box, public is what the box may show over the edge.",
    sk: "Čo asistenti čítajú vo vašom mene, vrátane spoločníka vo vašich AI nástrojoch. Súkromné sú tvoje dáta a asistenti, interné je tento box, verejné je to, čo môže box ukázať cez okraj.",
    de: "Was die Assistenten in deinem Namen lesen, auch der Begleiter in deinen KI-Werkzeugen. Privat sind deine Daten und Assistenten, intern diese Box, öffentlich das, was die Box über den Rand hinaus zeigen darf.",
  },

  // Git's three labels stay in git.ts; this pane asks what the assistant may read.
  "tag.visibility.label": {
    en: "What it may read",
    sk: "Čo smie čítať",
    de: "Was es lesen darf",
  },
  "tag.visibility.privateHint": {
    en: "Only your own data, your assistants and the people you add.",
    sk: "Len tvoje vlastné dáta, tvoji asistenti a ľudia, ktorých pridáš.",
    de: "Nur deine eigenen Daten, deine Assistenten und die Leute, die du hinzufügst.",
  },
  "tag.visibility.internalHint": {
    en: "Anything on this box, once you are signed in.",
    sk: "Čokoľvek na tomto boxe, po prihlásení.",
    de: "Alles auf dieser Box, sobald du angemeldet bist.",
  },
  "tag.visibility.publicHint": {
    en: "Anything the box may show over the edge, without signing in. An assistant reads; it never publishes.",
    sk: "Čokoľvek, čo môže box ukázať cez okraj, bez prihlásenia. Asistent číta, nikdy nepublikuje.",
    de: "Alles, was die Box über den Rand hinaus zeigen darf, ohne Anmeldung. Ein Assistent liest; er veröffentlicht nie.",
  },

  "tag.bots.title": { en: "Assistants", sk: "Asistenti", de: "Assistenten" },
  "tag.bots.summary": {
    en: "The assistants you tag in chat. An assistant reads only up to its visibility: private is your own data and assistants, internal anything on this box, public anything the box may show over the edge. An assistant reads; it never publishes.",
    sk: "Asistenti, ktorých v chate označíš. Asistent číta len do svojej viditeľnosti: súkromné sú tvoje dáta a asistenti, interné čokoľvek na tomto boxe, verejné čokoľvek, čo môže box ukázať cez okraj. Asistent číta, nikdy nepublikuje.",
    de: "Die Assistenten, die du im Chat ansprichst. Ein Assistent liest nur bis zu seiner Sichtbarkeit: privat deine eigenen Daten und Assistenten, intern alles auf dieser Box, öffentlich alles, was die Box über den Rand hinaus zeigen darf. Ein Assistent liest; er veröffentlicht nie.",
  },
  "tag.bots.new": { en: "New Assistant", sk: "Nový asistent", de: "Neuer Assistent" },
  "tag.bots.empty": { en: "No assistants yet.", sk: "Zatiaľ žiadni asistenti.", de: "Noch keine Assistenten." },
  "tag.bots.edit": { en: "Edit", sk: "Upraviť", de: "Bearbeiten" },
  "tag.bots.close": { en: "Close", sk: "Zavrieť", de: "Schließen" },
  "tag.bots.name": { en: "Name", sk: "Názov", de: "Name" },
  "tag.bots.prompt": { en: "What it does", sk: "Čo robí", de: "Was er macht" },
  "tag.bots.promptExample": {
    en: "Keeps track of what we decided and who does what.",
    sk: "Sleduje, na čom sme sa dohodli a kto čo robí.",
    de: "Behält im Blick, was wir beschlossen haben und wer was macht.",
  },
  "tag.bots.color": { en: "Colour", sk: "Farba", de: "Farbe" },
  "tag.bots.color.black": { en: "Black", sk: "Čierna", de: "Schwarz" },
  "tag.bots.color.brown": { en: "Brown", sk: "Hnedá", de: "Braun" },
  "tag.bots.color.red": { en: "Red", sk: "Červená", de: "Rot" },
  "tag.bots.color.orange": { en: "Orange", sk: "Oranžová", de: "Orange" },
  "tag.bots.color.amber": { en: "Amber", sk: "Jantárová", de: "Bernstein" },
  "tag.bots.color.green": { en: "Green", sk: "Zelená", de: "Grün" },
  "tag.bots.color.teal": { en: "Teal", sk: "Modrozelená", de: "Petrol" },
  "tag.bots.color.blue": { en: "Blue", sk: "Modrá", de: "Blau" },
  "tag.bots.color.purple": { en: "Purple", sk: "Fialová", de: "Violett" },
  "tag.bots.color.pink": { en: "Pink", sk: "Ružová", de: "Rosa" },
  "tag.bots.color.grey": { en: "Grey", sk: "Sivá", de: "Grau" },
  "tag.bots.icon": { en: "Mascot", sk: "Maskot", de: "Maskottchen" },
  "tag.bots.icon.star": { en: "Star", sk: "Hviezda", de: "Stern" },
  "tag.bots.icon.sparkles": { en: "Sparkles", sk: "Iskry", de: "Funkeln" },
  "tag.bots.icon.bot": { en: "Bot", sk: "Bot", de: "Bot" },
  "tag.bots.icon.brain": { en: "Brain", sk: "Mozog", de: "Gehirn" },
  "tag.bots.icon.robot": { en: "Robot", sk: "Robot", de: "Roboter" },
  "tag.bots.icon.heart": { en: "Heart", sk: "Srdce", de: "Herz" },
  "tag.bots.icon.leaf": { en: "Leaf", sk: "List", de: "Blatt" },
  "tag.bots.icon.sun": { en: "Sun", sk: "Slnko", de: "Sonne" },
  "tag.bots.icon.moon": { en: "Moon", sk: "Mesiac", de: "Mond" },
  "tag.bots.icon.bolt": { en: "Bolt", sk: "Blesk", de: "Blitz" },
  "tag.bots.icon.book": { en: "Book", sk: "Kniha", de: "Buch" },
  "tag.bots.icon.shield": { en: "Shield", sk: "Štít", de: "Schild" },
  "tag.bots.create": { en: "Create Assistant", sk: "Vytvoriť asistenta", de: "Assistenten erstellen" },
  "tag.bots.save": { en: "Save Assistant", sk: "Uložiť asistenta", de: "Assistenten speichern" },
  "tag.bots.newTitle": { en: "New Assistant", sk: "Nový asistent", de: "Neuer Assistent" },
  "tag.bots.newBody": {
    en: "An assistant reads the box at its visibility. It never publishes.",
    sk: "Asistent číta box podľa svojej viditeľnosti. Nikdy nepublikuje.",
    de: "Ein Assistent liest die Box gemäß seiner Sichtbarkeit. Er veröffentlicht nie.",
  },
  "tag.bots.editTitle": { en: "Edit Assistant", sk: "Upraviť asistenta", de: "Assistenten bearbeiten" },

  "tag.assistants.model": { en: "Model", sk: "Model", de: "Modell" },
  "tag.assistants.modelDefault": { en: "Box default ({model})", sk: "Predvolené boxu ({model})", de: "Box-Standard ({model})" },
  "tag.assistants.tps": { en: "tok/s", sk: "tok/s", de: "Tok/s" },
  "tag.assistants.on": { en: "ANSWERING", sk: "ODPOVEDÁ", de: "ANTWORTET" },
  "tag.assistants.off": { en: "PAUSED", sk: "ZASTAVENÝ", de: "PAUSIERT" },
  "tag.assistants.disable": { en: "Pause", sk: "Zastaviť", de: "Pause" },

  "tag.skills.title": { en: "Skills", sk: "Zručnosti", de: "Fähigkeiten" },
  "tag.skills.summary": {
    en: "Instructions an ask can take. The seeded ones come with the box; your own are yours to write, and none of them raises a clearance or grants a tool.",
    sk: "Pokyny, ktoré si dopyt môže vziať. Vstavané prichádzajú s boxom; vaše si píšete sami a žiadna nezvyšuje oprávnenie ani nedarí nástroj.",
    de: "Anweisungen, die eine Anfrage mitnimmt. Die mitgelieferten kommen mit der Box; deine schreibst du selbst, und keine hebt eine Freigabe oder vergibt ein Werkzeug.",
  },
  "tag.skills.slug": { en: "id (letters, digits, -)", sk: "id (písmená, číslice, -)", de: "Kennung (Buchstaben, Ziffern, -)" },
  "tag.skills.display": { en: "name shown", sk: "zobrazené meno", de: "Angezeigter Name" },
  "tag.skills.prompt": {
    en: "what it says (at most 2000 characters)",
    sk: "čo hovorí (najviac 2000 znakov)",
    de: "Was sie sagt (höchstens 2000 Zeichen)",
  },
  "tag.skills.builtin": { en: "LosOS", sk: "LosOS", de: "LosOS" },
  "tag.skills.own": { en: "yours", sk: "vaše", de: "Deine" },

  "tag.asks.title": { en: "Asks and conversations", sk: "Dopyty a rozhovory", de: "Anfragen und Gespräche" },
  "tag.asks.summary": {
    en: "Every ask on the queue, then the ones that answered, newest first.",
    sk: "Každý dopyt vo fronte, potom zodpovedané, najnovšie prednostne.",
    de: "Jede Anfrage in der Warteschlange, dann die beantworteten, neueste zuerst.",
  },
  "tag.asks.empty": {
    en: "Nothing asked yet.",
    sk: "Zatiaľ nič nebolo opýtané.",
    de: "Noch nichts gefragt.",
  },
  "tag.asks.done": { en: "answered", sk: "zodpovedané", de: "beantwortet" },
  "tag.jobs.row": { en: "on the queue", sk: "vo fronte", de: "In der Warteschlange" },

  // In the chat room, above the composer.
  "chat.suggest.title": {
    en: "Unanswered questions here — ask the assistant?",
    sk: "Nezodpovedané otázky — opýtať sa asistenta?",
    de: "Offene Fragen hier — den Assistenten fragen?",
  },
  "chat.suggest.ask": {
    en: "Ask {name}",
    sk: "Opýtať {name}",
    de: "{name} fragen",
  },
  "chat.suggest.dismiss": {
    en: "No thanks",
    sk: "Nie, ďakujem",
    de: "Nein, danke",
  },
});
