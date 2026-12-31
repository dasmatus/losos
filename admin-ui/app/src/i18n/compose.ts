import { defineMessages } from "./define";

/* The editor of an app's or a service's Compose file (src/apps/compose/). */
export default defineMessages({
  "compose.newTitle": { en: "Add a Compose app", sk: "Pridať aplikáciu zo súboru Compose", de: "Compose-App hinzufügen" },
  "compose.newShort": { en: "Add from Compose", sk: "Pridať z Compose", de: "Aus Compose hinzufügen" },
  "compose.title": { en: "Compose file of {name}", sk: "Súbor Compose: {name}", de: "Compose-Datei von {name}" },
  "compose.name": { en: "Name", sk: "Názov", de: "Name" },
  "compose.edit": { en: "Edit", sk: "Upraviť", de: "Bearbeiten" },
  "compose.editLabel": {
    en: "Edit the Compose file of {name}",
    sk: "Upraviť súbor Compose: {name}",
    de: "Compose-Datei von {name} bearbeiten",
  },
  "compose.editorLabel": { en: "Compose file", sk: "Súbor Compose", de: "Compose-Datei" },
  "compose.file.add": { en: "Add a file", sk: "Pridať súbor", de: "Datei hinzufügen" },
  "compose.file.addConfirm": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "compose.file.name": { en: "Name of the new file", sk: "Názov nového súboru", de: "Name der neuen Datei" },
  "compose.file.taken": {
    en: "There is already a file called {path}.",
    sk: "Súbor s názvom {path} už existuje.",
    de: "Es gibt schon eine Datei namens {path}.",
  },
  "compose.file.remove": { en: "Remove {path}", sk: "Odstrániť {path}", de: "{path} entfernen" },
  "compose.failed": { en: "{name} is not working", sk: "{name} nefunguje", de: "{name} funktioniert nicht" },
  "compose.wentBack": {
    en: "{name} still runs its version from before, because the new one did not start",
    sk: "{name} beží v predošlej verzii, lebo nová sa nespustila",
    de: "{name} läuft noch in der Version davor, weil die neue nicht gestartet ist",
  },
  "compose.refused": {
    en: "The box would not run this",
    sk: "Zariadenie by toto nespustilo",
    de: "Die Box würde das nicht ausführen",
  },
  "compose.save": { en: "Save and restart", sk: "Uložiť a reštartovať", de: "Speichern und neu starten" },
  "compose.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "compose.saving": { en: "Saving", sk: "Ukladá sa", de: "Wird gespeichert" },
  "compose.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "compose.worked": {
    en: "Load the version that worked",
    sk: "Načítať verziu, ktorá fungovala",
    de: "Funktionierende Version laden",
  },
  "compose.workedHint": {
    en: "Puts the last version that ran into the editor. Nothing changes on the box until you save.",
    sk: "Vloží do editora poslednú verziu, ktorá bežala. Na zariadení sa nič nezmení, kým ju neuložíte.",
    de: "Holt die letzte Version, die lief, in den Editor. Auf der Box ändert sich erst etwas, wenn du speicherst.",
  },
  "compose.reset": { en: "Use the Store's version", sk: "Použiť verziu z obchodu", de: "Version aus dem Store verwenden" },
  "compose.reset.title": {
    en: "Run {name} as the Store has it?",
    sk: "Spustiť {name} tak, ako je v obchode?",
    de: "{name} so ausführen, wie es im Store steht?",
  },
  "compose.reset.body": {
    en: "The Compose file written for this service is deleted. Its data stays.",
    sk: "Súbor Compose napísaný pre túto službu sa vymaže. Jej dáta zostanú.",
    de: "Die Compose-Datei, die für diesen Dienst geschrieben wurde, wird gelöscht. Seine Daten bleiben.",
  },
  "compose.reset.confirm": { en: "Use the Store's version", sk: "Použiť verziu z obchodu", de: "Version aus dem Store verwenden" },
  "compose.reset.done": {
    en: "{name} is starting with the Store's version",
    sk: "{name} sa spúšťa vo verzii z obchodu",
    de: "{name} startet mit der Version aus dem Store",
  },
  "compose.saved": { en: "{name} is restarting", sk: "{name} sa reštartuje", de: "{name} startet neu" },
  "compose.added": { en: "{name} is being installed", sk: "{name} sa inštaluje", de: "{name} wird installiert" },
  "compose.needName": {
    en: "Give the app a name with at least one letter.",
    sk: "Pomenujte aplikáciu názvom s aspoň jedným písmenom.",
    de: "Gib der App einen Namen mit mindestens einem Buchstaben.",
  },
  "compose.needText": { en: "The Compose file is empty.", sk: "Súbor Compose je prázdny.", de: "Die Compose-Datei ist leer." },
  "compose.nameTaken": {
    en: "There is already an app called {name}. Choose a different name.",
    sk: "Aplikácia s názvom {name} už existuje. Zvoľte iný názov.",
    de: "Es gibt schon eine App namens {name}. Wähle einen anderen Namen.",
  },
  "compose.notSaved": {
    en: "The box did not save it. Try again.",
    sk: "Zariadenie to neuložilo. Skúste to znova.",
    de: "Die Box hat es nicht gespeichert. Versuch es noch einmal.",
  },
  "compose.unread": {
    en: "The box could not read the Compose file.",
    sk: "Zariadenie nemohlo prečítať súbor Compose.",
    de: "Die Box konnte die Compose-Datei nicht lesen.",
  },
  "compose.again": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
});
