import { defineMessages } from "./define";

/* T3 Code: its switch on the Features pane and its group on the Machines
 * page (screens/settings/t3code-*.tsx). */

export default defineMessages({
  "panes.features.t3code.title": { en: "T3 Code", sk: "T3 Code", de: "T3 Code" },
  "panes.features.t3code.detail": {
    en: "Run agents for T3 Code in a virtual machine on this box. T3 Code itself runs on your edge, where you sign in once for all your boxes, and each new agent starts on the least busy of them.",
    sk: "Spúšťať agentov pre T3 Code vo virtuálnom stroji na tomto zariadení. Samotný T3 Code beží na vašom edge, kde sa prihlásite raz za všetky svoje zariadenia, a každý nový agent sa spustí na najmenej vyťaženom z nich.",
    de: "Agenten für T3 Code in einer virtuellen Maschine auf dieser Box ausführen. T3 Code selbst läuft auf deinem Edge, wo du dich einmal für alle deine Boxen anmeldest, und jeder neue Agent startet auf der am wenigsten ausgelasteten.",
  },
  "t3code.title": { en: "T3 Code", sk: "T3 Code", de: "T3 Code" },
  "t3code.hint": {
    en: "T3 Code runs on this box's edge and its agents in a virtual machine on this box. Whoever runs the edge can start programs in that machine and sees the projects in it, but not this box.",
    sk: "T3 Code beží na edge tohto zariadenia a jeho agenti vo virtuálnom stroji na tomto zariadení. Prevádzkovateľ edge môže v tomto stroji spúšťať programy a vidí projekty v ňom, ale nie toto zariadenie.",
    de: "T3 Code läuft auf dem Edge dieser Box und seine Agenten in einer virtuellen Maschine auf dieser Box. Wer den Edge betreibt, kann in dieser Maschine Programme starten und sieht die Projekte darin, aber nicht diese Box.",
  },
  "t3code.machine": {
    en: "Machine on this box",
    sk: "Stroj na tomto zariadení",
    de: "Maschine auf dieser Box",
  },
  "t3code.machine.hint": {
    en: "The virtual machine the agents run in. It needs no sign-in of its own.",
    sk: "Virtuálny stroj, v ktorom bežia agenti. Vlastné prihlásenie nepotrebuje.",
    de: "Die virtuelle Maschine, in der die Agenten laufen. Sie braucht keine eigene Anmeldung.",
  },
  "t3code.machine.ready": { en: "Ready", sk: "Pripravený", de: "Bereit" },
  "t3code.machine.agents": {
    en: { one: "{count} agent is running here", other: "{count} agents are running here" },
    sk: {
      one: "Beží tu {count} agent",
      few: "Bežia tu {count} agenti",
      many: "Beží tu {count} agentov",
      other: "Beží tu {count} agentov",
    },
    de: { one: "{count} Agent läuft hier", other: "{count} Agenten laufen hier" },
  },
  "t3code.state.starting": { en: "Starting", sk: "Spúšťa sa", de: "Startet" },
  "t3code.state.waiting": { en: "Waiting for sign-in", sk: "Čaká na prihlásenie", de: "Wartet auf Anmeldung" },
  "t3code.state.ready": { en: "Connected", sk: "Pripojený", de: "Verbunden" },
  "t3code.state.failed": { en: "Failed", sk: "Zlyhal", de: "Fehlgeschlagen" },
  "t3code.state.unavailable": { en: "Unavailable", sk: "Nedostupný", de: "Nicht verfügbar" },
  "t3code.code": { en: "Sign-in code", sk: "Prihlasovací kód", de: "Anmeldecode" },
  "t3code.copy": { en: "Copy", sk: "Kopírovať", de: "Kopieren" },
  "t3code.copied": { en: "Code copied", sk: "Kód skopírovaný", de: "Code kopiert" },
  "t3code.open": { en: "Open sign-in", sk: "Otvoriť prihlásenie", de: "Anmeldung öffnen" },
  "t3code.blocked.sharing": {
    en: "T3 Code cannot start until this box shares its disk.",
    sk: "T3 Code sa nespustí, kým toto zariadenie nezdieľa svoj disk.",
    de: "T3 Code startet erst, wenn diese Box ihre Festplatte teilt.",
  },
  "t3code.blocked.sharing.open": { en: "Share the disk", sk: "Zdieľať disk", de: "Festplatte teilen" },
  "t3code.blocked.hosting": {
    en: "T3 Code cannot start until this box may host virtual machines (losos.vms.host).",
    sk: "T3 Code sa nespustí, kým toto zariadenie nesmie hosťovať virtuálne stroje (losos.vms.host).",
    de: "T3 Code startet erst, wenn diese Box virtuelle Maschinen betreiben darf (losos.vms.host).",
  },
  "t3code.blocked.hosting.open": { en: "Open Advanced", sk: "Otvoriť Rozšírené", de: "Erweitert öffnen" },
  "t3code.blocked.mesh": {
    en: "T3 Code cannot start until this box is in a mesh.",
    sk: "T3 Code sa nespustí, kým toto zariadenie nie je v sieti mesh.",
    de: "T3 Code startet erst, wenn diese Box in einem Mesh ist.",
  },
  "t3code.blocked.mesh.open": { en: "Open Mesh", sk: "Otvoriť Mesh", de: "Mesh öffnen" },
  "t3code.kept.title": {
    en: "Disk of the T3 Code machine",
    sk: "Disk stroja T3 Code",
    de: "Festplatte der T3-Code-Maschine",
  },
  "t3code.kept.hint": {
    en: "T3 Code is off. Turn it on again and its machine uses this disk again.",
    sk: "T3 Code je vypnutý. Keď ho znova zapnete, jeho stroj použije tento disk znova.",
    de: "T3 Code ist aus. Schalte es wieder ein, dann nutzt seine Maschine diese Festplatte wieder.",
  },
  "t3code.kept.delete": { en: "Delete", sk: "Odstrániť", de: "Löschen" },
  "t3code.kept.deleteIt": {
    en: "Delete the disk of the T3 Code machine",
    sk: "Odstrániť disk stroja T3 Code",
    de: "Festplatte der T3-Code-Maschine löschen",
  },
  "t3code.kept.ask": {
    en: "Delete the disk of the T3 Code machine?",
    sk: "Odstrániť disk stroja T3 Code?",
    de: "Festplatte der T3-Code-Maschine löschen?",
  },
  "t3code.kept.askBody": {
    en: "Everything on that machine's disk is lost, including projects that were never pushed anywhere. This cannot be undone.",
    sk: "Všetko na disku tohto stroja sa stratí, aj projekty, ktoré nie sú uložené nikde inde. Nedá sa to vrátiť späť.",
    de: "Alles auf der Festplatte dieser Maschine geht verloren, auch Projekte, die sonst nirgends liegen. Das lässt sich nicht rückgängig machen.",
  },
  "t3code.kept.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "t3code.kept.confirm": { en: "Delete disk", sk: "Odstrániť disk", de: "Festplatte löschen" },
  "t3code.kept.done": {
    en: "Disk deleted",
    sk: "Disk odstránený",
    de: "Festplatte gelöscht",
  },
  "t3code.kept.failed": {
    en: "The disk was not deleted",
    sk: "Disk sa neodstránil",
    de: "Die Festplatte wurde nicht gelöscht",
  },
});
