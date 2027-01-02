/* Signing in to an edge gateway through a box, with the passkey someone has
 * there: the box's page (src/screens/gateway-approval.tsx) and the gateway's
 * (src/manage/through-box.tsx). */

import { defineMessages } from "./define";

export default defineMessages({
  "gatewayPasskey.title": {
    en: "Sign in to the edge gateway",
    sk: "Prihlásenie do edge gateway",
    de: "Am Edge-Gateway anmelden",
  },
  "gatewayPasskey.nothing": {
    en: "The edge gateway this box joined opens this page when one of its administrators signs in. Start on the gateway's page.",
    sk: "Túto stránku otvára edge gateway, ku ktorému je zariadenie pripojené, keď sa prihlasuje jeho administrátor. Začnite na stránke gateway.",
    de: "Das Edge-Gateway, mit dem diese Box verbunden ist, öffnet diese Seite, wenn sich einer seiner Administratoren anmeldet. Beginne auf der Seite des Gateways.",
  },
  "gatewayPasskey.summary": {
    en: "{gateway} asks this box who you are.",
    sk: "{gateway} sa pýta tohto zariadenia, kto ste.",
    de: "{gateway} fragt diese Box, wer du bist.",
  },
  "gatewayPasskey.body": {
    en: "Tell {gateway} that you are {name}? Continue only if you have just pressed the button on its page.",
    sk: "Povedať {gateway}, že ste {name}? Pokračujte, len ak ste práve stlačili tlačidlo na jeho stránke.",
    de: "{gateway} mitteilen, dass du {name} bist? Mach nur weiter, wenn du gerade auf dessen Seite auf die Schaltfläche gedrückt hast.",
  },
  "gatewayPasskey.yes": { en: "Continue", sk: "Pokračovať", de: "Weiter" },
  "gatewayPasskey.no": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "gatewayPasskey.secondStep": {
    en: "Your account here has no passkey or authenticator app, or you signed in without it. Add one, sign in again and then start again on the gateway's page.",
    sk: "Váš účet tu nemá prístupový kľúč ani overovaciu aplikáciu, alebo ste sa prihlásili bez nich. Pridajte ich, prihláste sa znova a potom začnite znova na stránke gateway.",
    de: "Dein Konto hat hier weder einen Passkey noch eine Authenticator-App, oder du hast dich ohne angemeldet. Füge eins davon hinzu, melde dich neu an und beginne dann noch einmal auf der Seite des Gateways.",
  },
  "gatewayPasskey.account": { en: "Your account", sk: "Váš účet", de: "Dein Konto" },
  "gatewayPasskey.signIn": {
    en: "Use your passkey on {box}",
    sk: "Použiť prístupový kľúč na {box}",
    de: "Deinen Passkey auf {box} verwenden",
  },
  "gatewayPasskey.section": { en: "Your passkey", sk: "Váš prístupový kľúč", de: "Dein Passkey" },
  "gatewayPasskey.linked": {
    en: "You sign in here with your account on {box}",
    sk: "Prihlasujete sa sem svojím účtom na {box}",
    de: "Du meldest dich hier mit deinem Konto auf {box} an",
  },
  "gatewayPasskey.linkedHint": {
    en: "Your name, password and code here keep working too.",
    sk: "Vaše meno, heslo a kód tu fungujú aj naďalej.",
    de: "Dein Name, dein Passwort und dein Code funktionieren hier weiterhin.",
  },
  "gatewayPasskey.unlink": { en: "Stop using it", sk: "Prestať používať", de: "Nicht mehr verwenden" },
  "gatewayPasskey.link": { en: "Use {box}", sk: "Použiť {box}", de: "{box} verwenden" },
  "gatewayPasskey.linkTitle": {
    en: "Sign in with the passkey you have on a box",
    sk: "Prihlasovať sa prístupovým kľúčom, ktorý máte na zariadení",
    de: "Mit dem Passkey anmelden, den du auf einer Box hast",
  },
  "gatewayPasskey.linkHint": {
    en: "The box asks you to confirm it once. Your account there needs a passkey or an authenticator app.",
    sk: "Zariadenie vás raz požiada o potvrdenie. Váš účet na ňom potrebuje prístupový kľúč alebo overovaciu aplikáciu.",
    de: "Die Box fragt dich einmal nach einer Bestätigung. Dein Konto dort braucht einen Passkey oder eine Authenticator-App.",
  },
  "gatewayPasskey.noBox": {
    en: "No box that joined this gateway is switched on now",
    sk: "Žiadne zariadenie pripojené k tomuto gateway nie je teraz zapnuté",
    de: "Keine Box, die mit diesem Gateway verbunden ist, ist gerade eingeschaltet",
  },
  "gatewayPasskey.done": {
    en: "From now on you can sign in with your passkey on {box}",
    sk: "Odteraz sa môžete prihlásiť prístupovým kľúčom na {box}",
    de: "Ab jetzt kannst du dich mit deinem Passkey auf {box} anmelden",
  },
  "gatewayPasskey.failed": {
    en: "The gateway did not accept the answer from your box",
    sk: "Gateway neprijal odpoveď z vášho zariadenia",
    de: "Das Gateway hat die Antwort deiner Box nicht angenommen",
  },
  "gatewayPasskey.late": {
    en: "It took longer than ten minutes, or your account on the box is not linked to an administrator here.",
    sk: "Trvalo to dlhšie ako desať minút alebo váš účet na zariadení nie je prepojený s administrátorom tu.",
    de: "Es hat länger als zehn Minuten gedauert, oder dein Konto auf der Box ist hier mit keinem Administrator verknüpft.",
  },
  "gatewayPasskey.here": {
    en: "You are not signed in at this address. Sign in here, then link your box again.",
    sk: "Na tejto adrese nie ste prihlásení. Prihláste sa tu a potom zariadenie prepojte znova.",
    de: "Du bist unter dieser Adresse nicht angemeldet. Melde dich hier an und verknüpfe deine Box dann noch einmal.",
  },
});
