import { defineMessages } from "./define";

/* The television (src/tv/view.tsx). A living-room screen, read from a
 * sofa: short labels, and the remote named in the one hint a screen
 * reader gets. */
export default defineMessages({
  "tv.landmark": { en: "Television", sk: "Televízor", de: "Fernseher" },
  "tv.remoteHint": {
    en: "Arrows move the ring. Enter opens it. Escape goes back. Home returns to the start.",
    sk: "Šípky posúvajú krúžok. Enter otvorí položku. Escape sa vráti. Home ide na začiatok.",
    de: "Pfeile bewegen den Ring. Enter öffnet ihn. Escape geht zurück. Home kehrt zum Anfang.",
  },
  "tv.home": { en: "Home", sk: "Domov", de: "Start" },
  "tv.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "tv.desk": { en: "Desk", sk: "Pracovný stôl", de: "Schreibtisch" },
  "tv.apps": { en: "Apps", sk: "Aplikácie", de: "Apps" },
  "tv.glance": { en: "At a glance", sk: "Na prvý pohľad", de: "Auf einen Blick" },
  "tv.health": { en: "The box", sk: "Zariadenie", de: "Die Box" },
  "tv.storage": { en: "Disk", sk: "Disk", de: "Platte" },
  "tv.storage.signIn": {
    en: "Sign in to see the disk",
    sk: "Prihláste sa, ak chcete vidieť disk",
    de: "Melde dich an, um die Platte zu sehen",
  },
  "tv.storage.unread": {
    en: "No reading yet",
    sk: "Zatiaľ bez údaja",
    de: "Noch kein Wert",
  },
  "tv.storage.of": {
    en: "{used} of {total}",
    sk: "{used} z {total}",
    de: "{used} von {total}",
  },
  "tv.storage.detail": {
    en: "Room in use on this box.",
    sk: "Miesto, ktoré toto zariadenie používa.",
    de: "Belegter Platz auf dieser Box.",
  },
  "tv.signIn": { en: "Sign in", sk: "Prihlásiť sa", de: "Anmelden" },
  "tv.signIn.body": {
    en: "The disk and the desk need a sign-in. The apps on the home screen do not.",
    sk: "Disk a pracovný stôl potrebujú prihlásenie. Aplikácie na domovskej obrazovke nie.",
    de: "Platte und Schreibtisch brauchen eine Anmeldung. Die Apps auf dem Startbildschirm nicht.",
  },
  "tv.signIn.name": { en: "Name", sk: "Meno", de: "Name" },
  "tv.signIn.password": { en: "Password", sk: "Heslo", de: "Passwort" },
  "tv.signIn.submit": { en: "Sign in", sk: "Prihlásiť sa", de: "Anmelden" },
  "tv.signIn.working": { en: "Signing in", sk: "Prihlasovanie", de: "Anmeldung läuft" },
  "tv.signIn.refused": {
    en: "That name or password was refused.",
    sk: "Toto meno alebo heslo bolo odmietnuté.",
    de: "Dieser Name oder dieses Passwort wurde abgelehnt.",
  },
  "tv.signIn.notYet": {
    en: "Sign-in is not answering yet. Try again in a moment.",
    sk: "Prihlásenie zatiaľ neodpovedá. Skúste to o chvíľu.",
    de: "Die Anmeldung antwortet noch nicht. Versuche es gleich noch einmal.",
  },
  "tv.desk.title": { en: "The desk", sk: "Pracovný stôl", de: "Der Schreibtisch" },
  "tv.desk.body": {
    en: "Settings, installs and forms are for a computer, up close. The television stays on this screen.",
    sk: "Nastavenia, inštalácie a formuláre sú pre počítač zblízka. Televízor zostáva na tejto obrazovke.",
    de: "Einstellungen, Installationen und Formulare sind für einen Computer aus der Nähe. Der Fernseher bleibt auf diesem Bildschirm.",
  },
  "tv.desk.open": { en: "Open the desk", sk: "Otvoriť pracovný stôl", de: "Schreibtisch öffnen" },
  "tv.desk.signOut": { en: "Sign out", sk: "Odhlásiť sa", de: "Abmelden" },
  "tv.health.ok": {
    en: "This box is answering.",
    sk: "Toto zariadenie odpovedá.",
    de: "Diese Box antwortet.",
  },
  "tv.health.down": {
    en: "This box is not answering.",
    sk: "Toto zariadenie neodpovedá.",
    de: "Diese Box antwortet nicht.",
  },
  "tv.health.checking": {
    en: "Checking whether this box is answering.",
    sk: "Overuje sa, či zariadenie odpovedá.",
    de: "Es wird geprüft, ob diese Box antwortet.",
  },

  // The app screens. They read the box's own APIs but offer no forms: the
  // footer line is always there so no one reaches for a control that is not.
  "tv.app.readOnly": {
    en: "Read only from the television",
    sk: "Z televízora iba na čítanie",
    de: "Nur lesen vom Fernseher aus",
  },
  "tv.showing": {
    en: "Showing {shown} of {total}",
    sk: "Zobrazených {shown} z {total}",
    de: "{shown} von {total} angezeigt",
  },
  "tv.loading": {
    en: "Reading from this box…",
    sk: "Čítanie z tohto zariadenia…",
    de: "Lesen von dieser Box…",
  },
  "tv.empty": {
    en: "Nothing here yet.",
    sk: "Zatiaľ tu nič nie je.",
    de: "Hier ist noch nichts.",
  },
  "tv.error": {
    en: "This box did not answer (code {status}).",
    sk: "Toto zariadenie neodpovedalo (kód {status}).",
    de: "Diese Box hat nicht geantwortet (Code {status}).",
  },
  "tv.signedOut.title": {
    en: "Sign in to read this app",
    sk: "Prihláste sa, ak chcete čítať túto aplikáciu",
    de: "Melde dich an, um diese App zu lesen",
  },
  "tv.signedOut.body": {
    en: "Sign in from a computer, then come back. This screen stays where it is.",
    sk: "Prihláste sa z počítača a potom sa vráťte. Táto obrazovka zostáva na mieste.",
    de: "Melde dich an einem Computer an und komm dann zurück. Dieser Bildschirm bleibt stehen.",
  },
  "tv.files.folder": {
    en: "Folder",
    sk: "Priečinok",
    de: "Ordner",
  },
  "tv.code.public": {
    en: "Public repositories",
    sk: "Verejné repozitáre",
    de: "Öffentliche Repositorys",
  },
  "tv.settings.host": { en: "Host name", sk: "Názov zariadenia", de: "Hostname" },
  "tv.settings.sharing": {
    en: "Shares its disk",
    sk: "Zdieľa svoj disk",
    de: "Teilt seine Platte",
  },
  "tv.settings.local": {
    en: "Shares on this network",
    sk: "Zdieľa v tejto sieti",
    de: "Teilt im lokalen Netz",
  },
  "tv.settings.proxy": { en: "Edge gateway", sk: "Okrajový proxy", de: "Edge-Gateway" },
  "tv.settings.cluster": { en: "Cluster", sk: "Klastre", de: "Cluster" },
  "tv.settings.compute": {
    en: "Shares compute",
    sk: "Zdieľa výpočtový výkon",
    de: "Teilt Rechenleistung",
  },
  "tv.settings.window": {
    en: "Compute window",
    sk: "Okno výpočtového výkonu",
    de: "Zeitfenster für Rechenleistung",
  },
  "tv.settings.apparmor": { en: "AppArmor", sk: "AppArmor", de: "AppArmor" },
  "tv.settings.malloc": { en: "Hardened malloc", sk: "Spevnený malloc", de: "Gehärtetes malloc" },
  "tv.settings.nosmt": { en: "No SMT", sk: "Bez SMT", de: "Kein SMT" },
  "tv.settings.usbguard": { en: "USBGuard", sk: "USBGuard", de: "USBGuard" },
  "tv.settings.notSet": { en: "Not set", sk: "Nenastavené", de: "Nicht gesetzt" },
  "tv.on": { en: "On", sk: "Zapnuté", de: "Ein" },
  "tv.off": { en: "Off", sk: "Vypnuté", de: "Aus" },
});
