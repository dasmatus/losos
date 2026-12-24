/* The first-run setup's pages: the titles and buttons that came with one
 * page per step. The rest of its words are in wizard.ts. */

import { defineMessages } from "./define";

export default defineMessages({
  "wizard.steps.password": {
    en: "One password for everything",
    sk: "Jedno heslo na všetko",
    de: "Ein Passwort für alles",
  },
  "wizard.signin.err.lost": {
    en: "It may have set the password all the same. Send the same password again to go on.",
    sk: "Heslo sa napriek tomu mohlo nastaviť. Pošlite to isté heslo znova a pokračujte.",
    de: "Das Passwort kann trotzdem gesetzt sein. Schick dasselbe Passwort noch einmal ab, um weiterzumachen.",
  },
  "wizard.steps.key": {
    en: "Keep the spare key",
    sk: "Odložte si náhradný kľúč",
    de: "Heb den Ersatzschlüssel auf",
  },
  "wizard.steps.passkey": {
    en: "Add a passkey",
    sk: "Pridajte prístupový kľúč",
    de: "Füge einen Passkey hinzu",
  },
  "wizard.trust.stay": {
    en: "Stay unencrypted",
    sk: "Zostať bez šifrovania",
    de: "Unverschlüsselt bleiben",
  },
  "wizard.trust.more": {
    en: "About this certificate",
    sk: "O tomto certifikáte",
    de: "Über dieses Zertifikat",
  },
  "wizard.passkey.notNow": {
    en: "Not now",
    sk: "Teraz nie",
    de: "Jetzt nicht",
  },
  "wizard.passkey.later": {
    en: "A passkey can wait",
    sk: "Prístupový kľúč počká",
    de: "Ein Passkey kann warten",
  },
  "wizard.desktop.home": {
    en: "Welcome home",
    sk: "Vitajte doma",
    de: "Willkommen zu Hause",
  },
});
