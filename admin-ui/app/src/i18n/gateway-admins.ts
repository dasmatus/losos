import { defineMessages } from "./define";

/* The admins of an edge gateway: their sign-in and their page
 * (src/manage/), and a box's list of what they changed on it
 * (src/screens/settings/gateway-changes.tsx). */

export default defineMessages({
  "admins.title": { en: "Administrators", sk: "Administrátori", de: "Administratoren" },
  "admins.summary": {
    en: "Who may sign in to this edge gateway by name. Each box records which of them changed what.",
    sk: "Kto sa môže prihlásiť do tohto edge gateway pod svojím menom. Každé zariadenie zaznamenáva, kto z nich čo zmenil.",
    de: "Wer sich an diesem Edge-Gateway mit Namen anmelden darf. Jede Box zeichnet auf, wer davon was geändert hat.",
  },
  "admins.name": { en: "Name", sk: "Meno", de: "Name" },
  "admins.password": { en: "Password", sk: "Heslo", de: "Passwort" },
  "admins.none": { en: "No administrators yet", sk: "Zatiaľ žiadni administrátori", de: "Noch keine Administratoren" },
  "admins.another": { en: "Another administrator", sk: "Ďalší administrátor", de: "Weiterer Administrator" },
  "admins.hint": {
    en: "Every administrator may change every setting here, the other administrators included. The manage key keeps working.",
    sk: "Každý administrátor tu môže zmeniť každé nastavenie vrátane ostatných administrátorov. Kľúč na správu funguje naďalej.",
    de: "Jeder Administrator darf hier alle Einstellungen ändern, auch die anderen Administratoren. Der Verwaltungsschlüssel funktioniert weiterhin.",
  },
  "admins.you": { en: "{name} (you)", sk: "{name} (vy)", de: "{name} (du)" },
  "admins.app.ready": { en: "Authenticator app set up", sk: "Overovacia aplikácia je nastavená", de: "Authenticator-App eingerichtet" },
  "admins.app.waiting": {
    en: "Sets up an authenticator app at the next sign-in",
    sk: "Overovaciu aplikáciu nastaví pri ďalšom prihlásení",
    de: "Richtet bei der nächsten Anmeldung eine Authenticator-App ein",
  },
  "admins.add": { en: "Add administrator", sk: "Pridať administrátora", de: "Administrator hinzufügen" },
  "admins.addBody": {
    en: "Give them this name and password. At the first sign-in they set up an authenticator app.",
    sk: "Dajte danej osobe toto meno a heslo. Pri prvom prihlásení si nastaví overovaciu aplikáciu.",
    de: "Gib der Person diesen Namen und dieses Passwort. Bei der ersten Anmeldung richtet sie eine Authenticator-App ein.",
  },
  "admins.added": { en: "Added {name}", sk: "Administrátor {name} je pridaný", de: "{name} hinzugefügt" },
  "admins.newPassword": { en: "New password", sk: "Nové heslo", de: "Neues Passwort" },
  "admins.newPasswordFor": { en: "New password for {name}", sk: "Nové heslo pre {name}", de: "Neues Passwort für {name}" },
  "admins.renewBody": {
    en: "This signs them out everywhere.",
    sk: "Tým sa tento administrátor všade odhlási.",
    de: "Damit wird die Person überall abgemeldet.",
  },
  "admins.forgetApp": {
    en: "Set up the authenticator app again",
    sk: "Nastaviť overovaciu aplikáciu znova",
    de: "Authenticator-App neu einrichten",
  },
  "admins.renewed": { en: "{name} has a new password", sk: "{name} má nové heslo", de: "{name} hat ein neues Passwort" },
  "admins.save": { en: "Save", sk: "Uložiť", de: "Speichern" },
  "admins.remove": { en: "Remove", sk: "Odobrať", de: "Entfernen" },
  "admins.removeTitle": { en: "Remove {name}?", sk: "Odobrať administrátora {name}?", de: "{name} entfernen?" },
  "admins.removeBody": {
    en: "They are signed out and cannot sign in to this edge gateway again.",
    sk: "Odhlási sa a do tohto edge gateway sa už neprihlási.",
    de: "Die Person wird abgemeldet und kann sich nicht mehr an diesem Edge-Gateway anmelden.",
  },
  "admins.removed": { en: "Removed {name}", sk: "Administrátor {name} je odobraný", de: "{name} entfernt" },
  "admins.failed": {
    en: "The administrators did not change",
    sk: "Administrátori sa nezmenili",
    de: "Die Administratoren wurden nicht geändert",
  },
  "admins.signIn.summary": {
    en: "Sign in with your administrator name and password.",
    sk: "Prihláste sa svojím menom a heslom administrátora.",
    de: "Melde dich mit deinem Administratornamen und Passwort an.",
  },
  "admins.signIn.next": { en: "Continue", sk: "Pokračovať", de: "Weiter" },
  "admins.signIn.key": { en: "Use the manage key", sk: "Použiť kľúč na správu", de: "Verwaltungsschlüssel verwenden" },
  "admins.signIn.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "admins.signIn.setUp": {
    en: "Scan this with an authenticator app, then type the six digits it shows.",
    sk: "Naskenujte toto overovacou aplikáciou a potom napíšte šesť číslic, ktoré ukáže.",
    de: "Scanne dies mit einer Authenticator-App und gib dann die sechs Ziffern ein, die sie zeigt.",
  },
  "admins.signIn.qr": {
    en: "QR code for the authenticator app",
    sk: "QR kód pre overovaciu aplikáciu",
    de: "QR-Code für die Authenticator-App",
  },
  "admins.signIn.wrong": {
    en: "The name, the password or the code is wrong, or it took longer than ten minutes.",
    sk: "Meno, heslo alebo kód nie sú správne alebo to trvalo dlhšie ako desať minút.",
    de: "Name, Passwort oder Code ist falsch, oder es hat länger als zehn Minuten gedauert.",
  },
  "admins.signIn.banned": {
    en: "Too many wrong tries. Wait five minutes.",
    sk: "Príliš veľa nesprávnych pokusov. Počkajte päť minút.",
    de: "Zu viele falsche Versuche. Warte fünf Minuten.",
  },
  "managed.changes.title": { en: "Changed by the edge gateway", sk: "Zmenené cez edge gateway", de: "Vom Edge-Gateway geändert" },
  "managed.changes.hint": {
    en: "The last 500 changes, newest first. This box writes the list itself, and the gateway cannot edit it.",
    sk: "Posledných 500 zmien, najnovšie prvé. Zoznam zapisuje toto zariadenie a edge gateway ho nevie upraviť.",
    de: "Die letzten 500 Änderungen, die neuesten zuerst. Diese Box schreibt die Liste selbst, und das Gateway kann sie nicht bearbeiten.",
  },
  "managed.changes.set": { en: "{name}: {value}", sk: "{name}: {value}", de: "{name}: {value}" },
  "managed.changes.default": { en: "{name}: default", sk: "{name}: predvolené", de: "{name}: Standard" },
  "managed.changes.refused": { en: "{route} (refused)", sk: "{route} (odmietnuté)", de: "{route} (abgelehnt)" },
  "managed.changes.by": { en: "{who}, {when}", sk: "{who}, {when}", de: "{who}, {when}" },
  "managed.changes.key": { en: "With the manage key", sk: "Kľúčom na správu", de: "Mit dem Verwaltungsschlüssel" },
  "managed.changes.unknown": { en: "Administrator not named", sk: "Administrátor neuvedený", de: "Administrator nicht genannt" },
  "managed.changes.more": { en: "Show all", sk: "Zobraziť všetky", de: "Alle anzeigen" },
});
