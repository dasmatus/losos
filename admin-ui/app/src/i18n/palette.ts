import { defineMessages } from "./define";

/* The command palette (src/palette/): Ctrl/Cmd+Shift+P, Ctrl/Cmd+K, a
 * colon, or the search button at the top of the sidebar. LosOS Cloud and
 * LosOS Repos are product names and stay the same in every language. */
export default defineMessages({
  "palette.title": { en: "Search", sk: "Hľadať", de: "Suchen" },
  "palette.label": {
    en: "Search pages, conversations, apps, files, notes, issues and actions",
    sk: "Hľadať stránky, konverzácie, aplikácie, súbory, poznámky, úlohy a akcie",
    de: "Seiten, Unterhaltungen, Apps, Dateien, Notizen, Issues und Aktionen durchsuchen",
  },
  "palette.placeholder": {
    en: "Search pages, conversations, apps, files, notes, issues and actions",
    sk: "Hľadať stránky, konverzácie, aplikácie, súbory, poznámky, úlohy a akcie",
    de: "Seiten, Unterhaltungen, Apps, Dateien, Notizen, Issues und Aktionen suchen",
  },
  "palette.open": {
    en: "Search or jump to ({shortcut})",
    sk: "Hľadať alebo prejsť na ({shortcut})",
    de: "Suchen oder springen ({shortcut})",
  },
  "palette.results": { en: "Results", sk: "Výsledky", de: "Ergebnisse" },
  "palette.looking": { en: "Looking", sk: "Hľadám", de: "Suche läuft" },
  "palette.noMatch": {
    en: "Nothing matches \"{query}\".",
    sk: "Hľadaniu „{query}“ nič nezodpovedá.",
    de: "Nichts passt zu „{query}“.",
  },

  "palette.group.pages": { en: "Pages", sk: "Stránky", de: "Seiten" },
  "palette.group.conversations": { en: "Conversations in LosOS Chat", sk: "Konverzácie v LosOS Chat", de: "Unterhaltungen in LosOS Chat" },
  "palette.conversation.invite": { en: "Invitation", sk: "Pozvánka", de: "Einladung" },
  "palette.group.people": { en: "People", sk: "Ľudia", de: "Personen" },
  "palette.group.apps": { en: "Apps", sk: "Aplikácie", de: "Apps" },
  "palette.group.notes": { en: "Notes", sk: "Poznámky", de: "Notizen" },
  "palette.group.files": { en: "Files in LosOS Cloud", sk: "Súbory v LosOS Cloud", de: "Dateien in LosOS Cloud" },
  "palette.group.workbooks": {
    en: "Workbooks in LosOS Sheets",
    sk: "Zošity v LosOS Sheets",
    de: "Arbeitsbücher in LosOS Sheets",
  },
  "palette.group.repos": {
    en: "Repositories in LosOS Repos",
    sk: "Repozitáre v LosOS Repos",
    de: "Repositorys in LosOS Repos",
  },
  "palette.group.issues": { en: "Issues in LosOS Repos", sk: "Úlohy v LosOS Repos", de: "Issues in LosOS Repos" },
  "palette.group.text": { en: "Text in files", sk: "Text v súboroch", de: "Text in Dateien" },
  "palette.group.actions": { en: "Actions", sk: "Akcie", de: "Aktionen" },

  "palette.inCloud": { en: "LosOS Cloud", sk: "LosOS Cloud", de: "LosOS Cloud" },
  "palette.inGit": { en: "LosOS Repos", sk: "LosOS Repos", de: "LosOS Repos" },

  "palette.files.looking": { en: "Looking in LosOS Cloud", sk: "Hľadám v LosOS Cloud", de: "Suche in LosOS Cloud" },
  "palette.files.signIn": {
    en: "File search works after your next sign-in with your password.",
    sk: "Hľadanie v súboroch začne fungovať po vašom ďalšom prihlásení heslom.",
    de: "Die Dateisuche funktioniert ab deiner nächsten Anmeldung mit dem Passwort.",
  },
  "palette.files.notUp": {
    en: "LosOS Cloud is not running, so its files cannot be searched.",
    sk: "LosOS Cloud nebeží, takže v jeho súboroch sa nedá hľadať.",
    de: "LosOS Cloud läuft nicht, darum lassen sich seine Dateien nicht durchsuchen.",
  },
  "palette.files.failed": {
    en: "LosOS Cloud did not answer.",
    sk: "LosOS Cloud neodpovedal.",
    de: "LosOS Cloud hat nicht geantwortet.",
  },
  "palette.notes.looking": { en: "Looking in your notes", sk: "Hľadám v poznámkach", de: "Suche in deinen Notizen" },
  "palette.notes.failed": {
    en: "The notes could not be searched.",
    sk: "V poznámkach sa nepodarilo hľadať.",
    de: "Die Notizen konnten nicht durchsucht werden.",
  },
  "palette.workbooks.looking": { en: "Looking in LosOS Sheets", sk: "Hľadám v LosOS Sheets", de: "Suche in LosOS Sheets" },
  "palette.workbooks.failed": {
    en: "LosOS Sheets did not answer.",
    sk: "LosOS Sheets neodpovedal.",
    de: "LosOS Sheets hat nicht geantwortet.",
  },
  "palette.issues.looking": { en: "Looking for issues", sk: "Hľadám úlohy", de: "Suche nach Issues" },
  "palette.issues.failed": {
    en: "LosOS Repos could not search its issues.",
    sk: "LosOS Repos nemohol prehľadať úlohy.",
    de: "LosOS Repos konnte seine Issues nicht durchsuchen.",
  },
  "palette.repos.looking": { en: "Looking in LosOS Repos", sk: "Hľadám v LosOS Repos", de: "Suche in LosOS Repos" },
  "palette.repos.notUp": { en: "LosOS Repos is not running.", sk: "LosOS Repos nebeží.", de: "LosOS Repos läuft nicht." },
  "palette.repos.failed": {
    en: "LosOS Repos did not answer.",
    sk: "LosOS Repos neodpovedal.",
    de: "LosOS Repos hat nicht geantwortet.",
  },
  "palette.text.looking": { en: "Looking inside files", sk: "Hľadám v obsahu súborov", de: "Suche in den Dateien" },
  "palette.text.partial": {
    en: "LosOS Cloud is still reading your files, so more may turn up.",
    sk: "LosOS Cloud ešte číta vaše súbory, takže môže pribudnúť viac.",
    de: "LosOS Cloud liest deine Dateien noch, es kann also mehr dazukommen.",
  },
  "palette.text.failed": {
    en: "The search inside files did not answer.",
    sk: "Hľadanie v obsahu súborov neodpovedalo.",
    de: "Die Suche in den Dateien hat nicht geantwortet.",
  },
  "palette.text.line": { en: "line {line}", sk: "riadok {line}", de: "Zeile {line}" },

  "palette.action.light": { en: "Use the light theme", sk: "Použiť svetlý vzhľad", de: "Helles Design verwenden" },
  "palette.action.dark": { en: "Use the dark theme", sk: "Použiť tmavý vzhľad", de: "Dunkles Design verwenden" },
  "palette.action.auto": {
    en: "Match the browser's theme",
    sk: "Vzhľad podľa prehliadača",
    de: "Design wie im Browser",
  },
  "palette.action.language": {
    en: "Switch to {language}",
    sk: "Prepnúť na {language}",
    de: "Auf {language} umstellen",
  },
  "palette.action.tour": { en: "Take the tour", sk: "Spustiť prehliadku", de: "Tour starten" },
  "palette.action.handbook": { en: "Open the handbook", sk: "Otvoriť príručku", de: "Handbuch öffnen" },

  "palette.hint.move": { en: "to move", sk: "posun", de: "bewegen" },
  "palette.hint.open": { en: "to open", sk: "otvoriť", de: "öffnen" },
  "palette.hint.close": { en: "to close", sk: "zavrieť", de: "schließen" },

  /* What each app can start (src/palette/tasks.ts), and the page on
   * screen's own controls (page-controls.ts). */
  "palette.group.here": { en: "On this page", sk: "Na tejto stránke", de: "Auf dieser Seite" },
  "palette.hint.actions": { en: "actions only", sk: "len akcie", de: "nur Aktionen" },
  "palette.turnOn": { en: "Turn on {name}", sk: "Zapnúť: {name}", de: "{name} einschalten" },
  "palette.turnOff": { en: "Turn off {name}", sk: "Vypnúť: {name}", de: "{name} ausschalten" },
  "palette.person.call": { en: "Call {name}", sk: "Zavolať: {name}", de: "{name} anrufen" },
  "palette.person.video": { en: "Video call {name}", sk: "Videohovor: {name}", de: "Videoanruf mit {name}" },
  "palette.task.mail": { en: "Write an email", sk: "Napísať e-mail", de: "E-Mail schreiben" },
  "palette.task.subscribe": { en: "Subscribe to a calendar", sk: "Odoberať kalendár", de: "Kalender abonnieren" },
  "palette.task.space": { en: "New wiki space", sk: "Nový priestor vo wiki", de: "Neuer Wiki-Bereich" },
  "palette.task.widget": { en: "Write a widget", sk: "Napísať widget", de: "Widget schreiben" },
  "palette.task.disk": { en: "Add a disk", sk: "Pridať disk", de: "Laufwerk hinzufügen" },
  "palette.task.token": { en: "New access token", sk: "Nový prístupový token", de: "Neues Zugriffstoken" },
});
