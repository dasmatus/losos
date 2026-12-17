import { defineMessages } from "./define";

/* Your account's second factors on a box that runs LosOS Login itself
 * (screens/settings/own-factors*.tsx): an authenticator app and passkeys,
 * added and removed right on the pane. */

export default defineMessages({
  "ownFactors.loading": {
    en: "Loading your second factors…",
    sk: "Načítavam vaše druhé faktory…",
    de: "Lade deine zweiten Faktoren…",
  },
  "ownFactors.failed": {
    en: "Could not load your second factors.",
    sk: "Vaše druhé faktory sa nepodarilo načítať.",
    de: "Deine zweiten Faktoren konnten nicht geladen werden.",
  },
  "ownFactors.add": { en: "Add", sk: "Pridať", de: "Hinzufügen" },
  "ownFactors.remove": { en: "Remove", sk: "Odstrániť", de: "Entfernen" },
  "ownFactors.appUnavailable": {
    en: "This box cannot keep an authenticator app yet. Ask an administrator.",
    sk: "Toto zariadenie zatiaľ nevie uložiť overovaciu aplikáciu. Obráťte sa na správcu.",
    de: "Diese Box kann noch keine Authenticator-App speichern. Frag eine Person mit Administratorrechten.",
  },
  "ownFactors.passkeyAdded": {
    en: "Added on {date}",
    sk: "Pridaný {date}",
    de: "Hinzugefügt am {date}",
  },
  "ownFactors.passkeyNew": { en: "New passkey", sk: "Nový prístupový kľúč", de: "Neuer Passkey" },
  "ownFactors.passkeyNewHint": {
    en: "Give it a name you will recognise, such as the computer or phone it is on. Your browser then asks you to make it.",
    sk: "Pomenujte ho tak, aby ste ho spoznali, napríklad podľa počítača alebo telefónu. Prehliadač vás potom vyzve, aby ste ho vytvorili.",
    de: "Gib ihm einen Namen, den du wiedererkennst, etwa den des Computers oder Telefons. Dein Browser fragt dann, ob er ihn anlegen soll.",
  },
  "ownFactors.passkeyLabel": { en: "Name", sk: "Názov", de: "Name" },
  "ownFactors.passkeyUnsupported": {
    en: "This browser cannot make passkeys.",
    sk: "Tento prehliadač nevie vytvárať prístupové kľúče.",
    de: "Dieser Browser kann keine Passkeys anlegen.",
  },
  "ownFactors.passkeyCancelled": {
    en: "No passkey was made.",
    sk: "Žiadny prístupový kľúč sa nevytvoril.",
    de: "Es wurde kein Passkey angelegt.",
  },
  "ownFactors.refused": {
    en: "LosOS Login refused the change.",
    sk: "LosOS Login zmenu odmietol.",
    de: "LosOS Login hat die Änderung abgelehnt.",
  },
  "ownFactors.banned": {
    en: "Too many wrong tries. Wait a few minutes and try again.",
    sk: "Príliš veľa nesprávnych pokusov. Počkajte niekoľko minút a skúste znova.",
    de: "Zu viele falsche Versuche. Warte ein paar Minuten und versuche es erneut.",
  },
  "ownFactors.signIn": {
    en: "Sign in again to change your second factors.",
    sk: "Ak chcete zmeniť druhé faktory, prihláste sa znova.",
    de: "Melde dich erneut an, um deine zweiten Faktoren zu ändern.",
  },
  "ownFactors.error": {
    en: "Something went wrong. Try again.",
    sk: "Niečo sa pokazilo. Skúste znova.",
    de: "Etwas ist schiefgegangen. Versuche es erneut.",
  },

  // ── Password again ───────────────────────────────────────────────────
  "ownFactors.confirm.title": {
    en: "Type your password",
    sk: "Zadajte heslo",
    de: "Gib dein Passwort ein",
  },
  "ownFactors.confirm.body": {
    en: "Changes to your second factors need your password from the last five minutes.",
    sk: "Zmeny druhých faktorov vyžadujú heslo zadané za posledných päť minút.",
    de: "Änderungen an deinen zweiten Faktoren brauchen dein Passwort aus den letzten fünf Minuten.",
  },
  "ownFactors.confirm.password": { en: "Password", sk: "Heslo", de: "Passwort" },
  "ownFactors.confirm.wrong": {
    en: "That password is not right.",
    sk: "Toto heslo nie je správne.",
    de: "Dieses Passwort stimmt nicht.",
  },
  "ownFactors.confirm.go": { en: "Continue", sk: "Pokračovať", de: "Weiter" },
  "ownFactors.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },

  // ── Authenticator app ────────────────────────────────────────────────
  "ownFactors.app.title": {
    en: "Add an authenticator app",
    sk: "Pridať overovaciu aplikáciu",
    de: "Authenticator-App hinzufügen",
  },
  "ownFactors.app.body": {
    en: "Open the link on the phone with your authenticator app, or type the key into it. Then enter the six-digit code it shows.",
    sk: "Otvorte odkaz v telefóne s overovacou aplikáciou alebo do nej zadajte kľúč. Potom zadajte šesťmiestny kód, ktorý zobrazí.",
    de: "Öffne den Link auf dem Telefon mit deiner Authenticator-App oder tippe den Schlüssel dort ein. Gib dann den sechsstelligen Code ein, den sie zeigt.",
  },
  "ownFactors.app.key": { en: "Key", sk: "Kľúč", de: "Schlüssel" },
  "ownFactors.app.link": {
    en: "Open in an authenticator app",
    sk: "Otvoriť v overovacej aplikácii",
    de: "In einer Authenticator-App öffnen",
  },
  "ownFactors.app.code": { en: "Code", sk: "Kód", de: "Code" },
  "ownFactors.app.wrong": {
    en: "That code is not right. Check the time on your phone and try the next one.",
    sk: "Tento kód nie je správny. Skontrolujte čas v telefóne a skúste ďalší.",
    de: "Dieser Code stimmt nicht. Prüfe die Uhrzeit auf deinem Telefon und versuche den nächsten.",
  },
  "ownFactors.app.save": { en: "Add the app", sk: "Pridať aplikáciu", de: "App hinzufügen" },
});
