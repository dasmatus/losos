import { defineMessages } from "./define";

/* T3 Code: its switch on the Features pane and its group on the Machines
 * page (screens/settings/t3code-*.tsx). */

export default defineMessages({
  "panes.features.t3code.title": { en: "T3 Code", sk: "T3 Code", de: "T3 Code" },
  "panes.features.t3code.detail": {
    en: "Run T3 Code in virtual machines of its own on this box. Each one starts by itself and shows a code on the Machines page, which you enter once to sign it in to your T3 Connect account.",
    sk: "Spúšťať T3 Code na tomto zariadení vo vlastných virtuálnych strojoch. Každý sa spustí sám a na stránke Stroje ukáže kód, ktorým ho raz prihlásite do svojho účtu T3 Connect.",
    de: "T3 Code auf dieser Box in eigenen virtuellen Maschinen ausführen. Jede startet von selbst und zeigt auf der Seite Maschinen einen Code, mit dem du sie einmal bei deinem T3-Connect-Konto anmeldest.",
  },
  "t3code.title": { en: "T3 Code", sk: "T3 Code", de: "T3 Code" },
  "t3code.hint": {
    en: "Virtual machines on this box that run T3 Code. Sign each one in once and it appears in your T3 Connect account.",
    sk: "Virtuálne stroje na tomto zariadení, na ktorých beží T3 Code. Každý raz prihláste a objaví sa vo vašom účte T3 Connect.",
    de: "Virtuelle Maschinen auf dieser Box, auf denen T3 Code läuft. Melde jede einmal an, dann erscheint sie in deinem T3-Connect-Konto.",
  },
  "t3code.machine": { en: "Machine {number}", sk: "Stroj {number}", de: "Maschine {number}" },
  "t3code.state.starting": { en: "Starting", sk: "Spúšťa sa", de: "Startet" },
  "t3code.state.waiting": { en: "Waiting for sign-in", sk: "Čaká na prihlásenie", de: "Wartet auf Anmeldung" },
  "t3code.state.ready": { en: "Connected", sk: "Pripojený", de: "Verbunden" },
  "t3code.state.failed": { en: "Failed", sk: "Zlyhal", de: "Fehlgeschlagen" },
  "t3code.state.unavailable": { en: "Unavailable", sk: "Nedostupný", de: "Nicht verfügbar" },
  "t3code.code": { en: "Sign-in code", sk: "Prihlasovací kód", de: "Anmeldecode" },
  "t3code.copy": { en: "Copy", sk: "Kopírovať", de: "Kopieren" },
  "t3code.copied": { en: "Code copied", sk: "Kód skopírovaný", de: "Code kopiert" },
  "t3code.open": { en: "Open sign-in", sk: "Otvoriť prihlásenie", de: "Anmeldung öffnen" },
  "t3code.count": { en: "Number of machines", sk: "Počet strojov", de: "Anzahl der Maschinen" },
  "t3code.count.hint": {
    en: "A free T3 Connect account links up to 3 machines. The disk of a machine you take away stays here until you delete it.",
    sk: "Bezplatný účet T3 Connect prepojí najviac 3 stroje. Disk stroja, ktorý uberiete, tu zostane, kým ho neodstránite.",
    de: "Ein kostenloses T3-Connect-Konto verbindet bis zu 3 Maschinen. Die Festplatte einer entfernten Maschine bleibt hier, bis du sie löschst.",
  },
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
  "t3code.kept.title": { en: "Disk of machine {number}", sk: "Disk stroja {number}", de: "Festplatte von Maschine {number}" },
  "t3code.kept.hint": {
    en: "This machine no longer runs. Raise the number of machines to use its disk again.",
    sk: "Tento stroj už nebeží. Ak chcete jeho disk znova použiť, zvýšte počet strojov.",
    de: "Diese Maschine läuft nicht mehr. Erhöhe die Anzahl der Maschinen, um ihre Festplatte wieder zu nutzen.",
  },
  "t3code.kept.delete": { en: "Delete", sk: "Odstrániť", de: "Löschen" },
  "t3code.kept.deleteOne": {
    en: "Delete the disk of machine {number}",
    sk: "Odstrániť disk stroja {number}",
    de: "Festplatte von Maschine {number} löschen",
  },
  "t3code.kept.ask": {
    en: "Delete the disk of machine {number}?",
    sk: "Odstrániť disk stroja {number}?",
    de: "Festplatte von Maschine {number} löschen?",
  },
  "t3code.kept.askBody": {
    en: "Everything on that machine's disk is lost, including projects that were never pushed anywhere. This cannot be undone.",
    sk: "Všetko na disku tohto stroja sa stratí, aj projekty, ktoré nie sú uložené nikde inde. Nedá sa to vrátiť späť.",
    de: "Alles auf der Festplatte dieser Maschine geht verloren, auch Projekte, die sonst nirgends liegen. Das lässt sich nicht rückgängig machen.",
  },
  "t3code.kept.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "t3code.kept.confirm": { en: "Delete disk", sk: "Odstrániť disk", de: "Festplatte löschen" },
  "t3code.kept.done": {
    en: "Disk of machine {number} deleted",
    sk: "Disk stroja {number} odstránený",
    de: "Festplatte von Maschine {number} gelöscht",
  },
  "t3code.kept.failed": {
    en: "The disk was not deleted",
    sk: "Disk sa neodstránil",
    de: "Die Festplatte wurde nicht gelöscht",
  },
});
