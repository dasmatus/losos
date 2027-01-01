import { defineMessages } from "./define";

/* Repairs with OpenCode: the button, why an attempt ended, the limits
 * (store/repairs/) and the switches (screens/settings/ai-repairs.tsx). */
export default defineMessages({
  "repairs.title": { en: "Repairs", sk: "Opravy", de: "Reparaturen" },
  "repairs.hint": {
    en: "The box first tries the Compose file the project itself gives out. If that does not help, OpenCode looks for the reason and suggests settings. The box checks each one, tries it, and puts the old settings back if the service still does not work.",
    sk: "Zariadenie najprv vyskúša súbor Compose, ktorý zverejnil samotný projekt. Ak nepomôže, OpenCode hľadá príčinu a navrhuje nastavenia. Zariadenie každé skontroluje, vyskúša a vráti pôvodné nastavenia, ak služba ani potom nefunguje.",
    de: "Die Box probiert zuerst die Compose-Datei aus, die das Projekt selbst veröffentlicht. Hilft sie nicht, sucht OpenCode den Grund und schlägt Einstellungen vor. Die Box prüft jede, probiert sie aus und stellt die alten wieder her, wenn der Dienst weiterhin nicht funktioniert.",
  },
  "repairs.repair": { en: "Repair", sk: "Opraviť", de: "Reparieren" },
  "repairs.repairing": { en: "Repairing…", sk: "Opravuje sa…", de: "Wird repariert…" },
  "repairs.repairLabel": { en: "Repair {name}", sk: "Opraviť {name}", de: "{name} reparieren" },
  "repairs.busy": {
    en: "The box repairs one service at a time.",
    sk: "Zariadenie opravuje vždy len jednu službu.",
    de: "Die Box repariert immer nur einen Dienst.",
  },
  "repairs.col.result": { en: "Result", sk: "Výsledok", de: "Ergebnis" },
  "repairs.col.when": { en: "When", sk: "Kedy", de: "Wann" },
  "repairs.changed": { en: "Changed: {what}", sk: "Zmenené: {what}", de: "Geändert: {what}" },
  "repairs.tried": { en: "Tried: {what}", sk: "Vyskúšané: {what}", de: "Ausprobiert: {what}" },
  "repairs.source": { en: "Source: {host}", sk: "Zdroj: {host}", de: "Quelle: {host}" },
  "repairs.set.environment": { en: "variable {name}", sk: "premenná {name}", de: "Variable {name}" },
  "repairs.set.command": { en: "command", sk: "príkaz", de: "Befehl" },
  "repairs.set.healthcheck": { en: "health check", sk: "kontrola stavu", de: "Zustandsprüfung" },
  "repairs.set.imageTag": { en: "image version", sk: "verzia obrazu", de: "Version des Images" },
  "repairs.set.volumePath": { en: "folder of {name}", sk: "priečinok pre {name}", de: "Ordner von {name}" },
  "repairs.set.port": { en: "port of the page", sk: "port stránky", de: "Port der Seite" },
  "repairs.state.done": { en: "Repaired", sk: "Opravené", de: "Repariert" },
  "repairs.state.running": { en: "Repairing", sk: "Opravuje sa", de: "Wird repariert" },
  "repairs.state.waiting": { en: "Waiting", sk: "Čaká", de: "Wartet" },
  "repairs.state.skipped": { en: "Your turn", sk: "Je to na vás", de: "Du bist dran" },
  "repairs.state.failed": { en: "Not repaired", sk: "Neopravené", de: "Nicht repariert" },
  "repairs.state.refused": { en: "Not allowed", sk: "Nedovolené", de: "Nicht erlaubt" },
  "repairs.code.running": {
    en: "The box is trying the project's own file, or OpenCode is looking for the reason.",
    sk: "Zariadenie skúša súbor od projektu alebo OpenCode hľadá príčinu.",
    de: "Die Box probiert die Datei des Projekts aus, oder OpenCode sucht den Grund.",
  },
  "repairs.code.repaired": { en: "It works with the new settings.", sk: "S novými nastaveniami funguje.", de: "Mit den neuen Einstellungen funktioniert er." },
  "repairs.code.noHelp": {
    en: "The new settings did not help, so the old ones are back.",
    sk: "Nové nastavenia nepomohli, preto sú späť pôvodné.",
    de: "Die neuen Einstellungen haben nicht geholfen, deshalb gelten wieder die alten.",
  },
  "repairs.code.projectFile": {
    en: "It works with the project's own Compose file, changed to fit this box. Your passwords and data are as they were.",
    sk: "Funguje so súborom Compose od projektu, upraveným pre toto zariadenie. Vaše heslá a dáta zostali, ako boli.",
    de: "Mit der Compose-Datei des Projekts, angepasst an diese Box, funktioniert er. Deine Passwörter und Daten sind geblieben.",
  },
  "repairs.code.projectNoHelp": {
    en: "The project's own Compose file did not help, so the old settings are back. OpenCode is asked next, unless a limit is reached.",
    sk: "Súbor Compose od projektu nepomohol, preto sú späť pôvodné nastavenia. Ďalej sa zariadenie opýta OpenCode, ak nie je dosiahnutý limit.",
    de: "Die Compose-Datei des Projekts hat nicht geholfen, deshalb gelten wieder die alten Einstellungen. Als Nächstes wird OpenCode gefragt, wenn kein Limit erreicht ist.",
  },
  "repairs.code.notSaved": {
    en: "The new settings could not be saved. Nothing changed.",
    sk: "Nové nastavenia sa nepodarilo uložiť. Nič sa nezmenilo.",
    de: "Die neuen Einstellungen ließen sich nicht speichern. Nichts wurde geändert.",
  },
  "repairs.code.byHand": {
    en: "The box may not make the change that is needed. You can.",
    sk: "Potrebnú zmenu zariadenie urobiť nesmie. Vy áno.",
    de: "Die nötige Änderung darf die Box nicht machen. Du kannst es.",
  },
  "repairs.code.notFollowed": {
    en: "OpenCode only suggested changes that are not allowed. Nothing changed.",
    sk: "OpenCode navrhol len nedovolené zmeny. Nič sa nezmenilo.",
    de: "OpenCode hat nur Änderungen vorgeschlagen, die nicht erlaubt sind. Nichts wurde geändert.",
  },
  "repairs.code.notStarted": {
    en: "OpenCode did not start on this box. Settings > Logs says why. Nothing changed.",
    sk: "OpenCode sa na tomto zariadení nespustil. Dôvod je v Nastavenia > Záznamy. Nič sa nezmenilo.",
    de: "OpenCode ist auf dieser Box nicht gestartet. Der Grund steht unter Einstellungen > Protokolle. Nichts wurde geändert.",
  },
  "repairs.code.interrupted": {
    en: "The box restarted during the repair. Nothing changed.",
    sk: "Zariadenie sa počas opravy reštartovalo. Nič sa nezmenilo.",
    de: "Die Box wurde während der Reparatur neu gestartet. Nichts wurde geändert.",
  },
  "repairs.code.serviceLimit": {
    en: "This service had three attempts today.",
    sk: "Táto služba mala dnes tri pokusy.",
    de: "Für diesen Dienst gab es heute drei Versuche.",
  },
  "repairs.code.boxLimit": {
    en: "The box asked OpenCode as often as it may in a day.",
    sk: "Zariadenie sa OpenCode opýtalo toľkokrát, koľko za deň smie.",
    de: "Die Box hat OpenCode so oft gefragt, wie sie es an einem Tag darf.",
  },
  "repairs.code.modelLimit": {
    en: "None of OpenCode's free models answers now. They are at their limit, or did not respond.",
    sk: "Teraz neodpovedá žiadny z bezplatných modelov OpenCode. Sú na svojom limite alebo nereagovali.",
    de: "Gerade antwortet keines der kostenlosen Modelle von OpenCode. Sie sind an ihrem Limit oder haben nicht reagiert.",
  },
  "repairs.code.privateRegistry": {
    en: "{image} is not from a public registry the box knows. Nothing about this service was sent to OpenCode.",
    sk: "{image} nie je z verejného registra, ktorý zariadenie pozná. O tejto službe sa OpenCode neodoslalo nič.",
    de: "{image} kommt aus keiner öffentlichen Registry, die die Box kennt. Über diesen Dienst wurde nichts an OpenCode gesendet.",
  },
  "repairs.code.needsAccount": {
    en: "{image} is private, or does not exist. Nothing about this service was sent to OpenCode.",
    sk: "{image} je súkromný alebo neexistuje. O tejto službe sa OpenCode neodoslalo nič.",
    de: "{image} ist privat oder existiert nicht. Über diesen Dienst wurde nichts an OpenCode gesendet.",
  },
  "repairs.code.unproven": {
    en: "The registry did not say whether {image} is public. Nothing about this service was sent to OpenCode.",
    sk: "Register nepovedal, či je {image} verejný. O tejto službe sa OpenCode neodoslalo nič.",
    de: "Die Registry hat nicht gesagt, ob {image} öffentlich ist. Über diesen Dienst wurde nichts an OpenCode gesendet.",
  },
  "repairs.code.localImage": {
    en: "{image} was built on this box. Nothing about this service was sent to OpenCode.",
    sk: "{image} bol zostavený na tomto zariadení. O tejto službe sa OpenCode neodoslalo nič.",
    de: "{image} wurde auf dieser Box gebaut. Über diesen Dienst wurde nichts an OpenCode gesendet.",
  },
  "repairs.code.noImages": {
    en: "The service names no image. Nothing about it was sent to OpenCode.",
    sk: "Služba neuvádza žiadny obraz. OpenCode sa o nej neodoslalo nič.",
    de: "Der Dienst nennt kein Image. Über ihn wurde nichts an OpenCode gesendet.",
  },
  "repairs.again": { en: "The box asks again on {when}.", sk: "Zariadenie sa opýta znova {when}.", de: "Die Box fragt wieder am {when}." },
  "repairs.settings.group": { en: "Repairs", sk: "Opravy", de: "Reparaturen" },
  "repairs.settings.hint": {
    en: "The box first looks for the project's own Compose file on Docker Hub and GitHub, which learn the name of the image. OpenCode runs in a container of its own and only reads the web. It gets the settings and the error lines of the broken service, with passwords, names and addresses taken out. It never hears of a service with a private image.",
    sk: "Zariadenie najprv hľadá súbor Compose od projektu na Docker Hube a GitHube, ktoré sa dozvedia názov obrazu. OpenCode beží vo vlastnom kontajneri a iba číta web. Dostane nastavenia a chybové riadky nefunkčnej služby bez hesiel, mien a adries. O službe so súkromným obrazom sa nikdy nedozvie.",
    de: "Die Box sucht zuerst die Compose-Datei des Projekts auf Docker Hub und GitHub, die dabei den Namen des Images erfahren. OpenCode läuft in einem eigenen Container und liest nur im Web. Es bekommt die Einstellungen und Fehlerzeilen des defekten Dienstes, ohne Passwörter, Namen und Adressen. Von einem Dienst mit privatem Image erfährt es nie.",
  },
  "repairs.settings.help": { en: "What is sent, and what never is", sk: "Čo sa odosiela a čo nikdy", de: "Was gesendet wird und was nie" },
  "repairs.settings.enable.title": { en: "Repair broken services with OpenCode", sk: "Opravovať nefunkčné služby pomocou OpenCode", de: "Defekte Dienste mit OpenCode reparieren" },
  "repairs.settings.enable.detail": {
    en: "Experimental. This one does not run on the box: it sends the service's settings to a model hosted by OpenCode.",
    sk: "Experimentálne. Toto nebeží na zariadení: nastavenia služby odošle modelu, ktorý prevádzkuje OpenCode.",
    de: "Experimentell. Dies läuft nicht auf der Box: Die Einstellungen des Dienstes gehen an ein Modell, das OpenCode betreibt.",
  },
  "repairs.settings.automatic.title": { en: "Start repairs by itself", sk: "Spúšťať opravy samostatne", de: "Reparaturen von selbst starten" },
  "repairs.settings.automatic.detail": {
    en: "Off, the box repairs only what you press Repair on in the Store.",
    sk: "Vypnuté: zariadenie opraví len to, pri čom v Obchode stlačíte Opraviť.",
    de: "Aus: Die Box repariert nur, wofür du im Store auf Reparieren drückst.",
  },
});
