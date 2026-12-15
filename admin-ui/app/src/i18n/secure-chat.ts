import { defineMessages } from "./define";

/* Super duper secure messaging mode in LosOS Chat (src/chat/secure/,
 * src/chat/secure/popup.tsx): SimpleX conversations beside the Matrix
 * rooms, and the card that suggests them when a room looks sensitive. */

export default defineMessages({
  "superDuperSecureMessaging.title": {
    en: "Super duper secure messaging mode (SDSMM)",
    sk: "Super duper bezpečný režim správ (SDSMM)",
    de: "Super-duper-sicherer Nachrichtenmodus (SDSMM)",
  },
  "superDuperSecureMessaging.section": {
    en: "SDSMM",
    sk: "SDSMM",
    de: "SDSMM",
  },
  "superDuperSecureMessaging.unreachable": {
    en: "SimpleX is not answering yet. Trying again…",
    sk: "SimpleX zatiaľ neodpovedá. Skúšame znova…",
    de: "SimpleX antwortet noch nicht. Wir versuchen es weiter…",
  },
  "superDuperSecureMessaging.newChat": {
    en: "New SDSMM chat",
    sk: "Nový SDSMM chat",
    de: "Neuer SDSMM-Chat",
  },
  "superDuperSecureMessaging.newChatLead": {
    en: "Add someone by a one-time invitation, or use an invitation someone sent you.",
    sk: "Pridajte niekoho jednorazovou pozvánkou, alebo použite pozvánku, ktorú vám niekto poslal.",
    de: "Füge jemanden mit einer Einmal-Einladung hinzu, oder nimm eine Einladung an, die du erhalten hast.",
  },
  "superDuperSecureMessaging.makeInvitation": {
    en: "Make an invitation",
    sk: "Vytvoriť pozvánku",
    de: "Einladung erstellen",
  },
  "superDuperSecureMessaging.useInvitation": {
    en: "Use an invitation",
    sk: "Použiť pozvánku",
    de: "Einladung verwenden",
  },
  "superDuperSecureMessaging.invitationLead": {
    en: "Share this one-time link or QR code with the person or people who should connect.",
    sk: "Zdieľajte tento jednorazový odkaz alebo QR kód s človekom alebo ľuďmi, ktorí sa majú pripojiť.",
    de: "Teile diesen Einmal-Link oder QR-Code mit den Personen, die sich verbinden sollen.",
  },
  "superDuperSecureMessaging.invitationOnce": {
    en: "This invitation works once.",
    sk: "Táto pozvánka funguje raz.",
    de: "Diese Einladung funktioniert einmal.",
  },
  "superDuperSecureMessaging.pasteLink": {
    en: "Paste an invitation link",
    sk: "Vložte odkaz na pozvánku",
    de: "Füge einen Einladungslink ein",
  },
  "superDuperSecureMessaging.useInvitationLead": {
    en: "Paste a SimpleX invitation link. You can also open a link someone sent you in the LosOS app.",
    sk: "Vložte odkaz na pozvánku SimpleX. Odkaz, ktorý vám niekto poslal, môžete otvoriť aj v aplikácii LosOS app.",
    de: "Füge einen SimpleX-Einladungslink ein. Einen Link, den du erhalten hast, kannst du auch in der LosOS app öffnen.",
  },
  "superDuperSecureMessaging.copy": { en: "Copy", sk: "Kopírovať", de: "Kopieren" },
  "superDuperSecureMessaging.copied": { en: "Copied", sk: "Skopírované", de: "Kopiert" },
  "superDuperSecureMessaging.qr": { en: "Invitation QR code", sk: "QR kód pozvánky", de: "QR-Code der Einladung" },
  "superDuperSecureMessaging.loading": { en: "Loading…", sk: "Načítava sa…", de: "Wird geladen…" },
  "superDuperSecureMessaging.failed": { en: "That did not work. Try again.", sk: "To sa nepodarilo. Skúste to znova.", de: "Das hat nicht funktioniert. Versuch es noch einmal." },
  "superDuperSecureMessaging.noChats": { en: "No conversations yet.", sk: "Zatiaľ žiadne konverzácie.", de: "Noch keine Unterhaltungen." },
  "superDuperSecureMessaging.emptyTitle": { en: "No messages yet.", sk: "Zatiaľ žiadne správy.", de: "Noch keine Nachrichten." },
  "superDuperSecureMessaging.emptyLead": {
    en: "Messages in this conversation stay out of Matrix. Write something to start.",
    sk: "Správy v tejto konverzácii neprejdú cez Matrix. Napíšte niečo a začnite.",
    de: "Nachrichten in dieser Unterhaltung bleiben aus Matrix heraus. Schreib etwas, um anzufangen.",
  },
  "superDuperSecureMessaging.placeholder": { en: "Message", sk: "Správa", de: "Nachricht" },
  "superDuperSecureMessaging.send": { en: "Send", sk: "Odoslať", de: "Senden" },
  "superDuperSecureMessaging.guarantees": {
    en: "No user identifiers; contacts join only by one-time invitation. End-to-end encrypted with double ratchet and post-quantum KEM; relays cannot read. Tor by default, preferring .onion relays, so no relay sees the box's IP; private routing always on. Database encrypted at rest. Messages never touch Matrix/Synapse; nothing leaves except encrypted to SimpleX relays; no message content is logged.",
    sk: "Žiadne používateľské identifikátory; kontakty sa pripájajú iba jednorazovou pozvánkou. End-to-end šifrovanie s double ratchet a post-kvantovým KEM; prenosové servery nemôžu čítať. Predvolene Tor, s uprednostnením .onion relays, takže žiadny relay nevidí IP boxu; súkromné smerovanie je vždy zapnuté. Databáza je šifrovaná v kľude. Správy sa nikdy nedotýkajú Matrix/Synapse; von ide len šifrované na SimpleX relays; obsah správ sa nezaznamenáva.",
    de: "Keine Nutzerkennungen; Kontakte kommen nur per Einmal-Einladung dazu. Ende-zu-Ende-Verschlüsselung mit Double Ratchet und Post-Quantum-KEM; Relays können nicht mitlesen. Tor ist standardmäßig an, .onion-Relays werden bevorzugt, damit kein Relay die IP der Box sieht; private Routing ist immer an. Datenbank im Ruhezustand verschlüsselt. Nachrichten berühren nie Matrix/Synapse; nichts verlässt die Box außer verschlüsselt zu SimpleX-Relays; keine Nachrichteninhalte werden protokolliert.",
  },
  "superDuperSecureMessaging.switch": { en: "Switch to SDSMM", sk: "Prepnúť na SDSMM", de: "Zu SDSMM wechseln" },
  "superDuperSecureMessaging.switchFailed": { en: "The switch did not work. Try again.", sk: "Prepnutie sa nepodarilo. Skúste to znova.", de: "Der Wechsel hat nicht funktioniert. Versuch es noch einmal." },
  "superDuperSecureMessaging.switched": {
    en: "This conversation continues in SDSMM",
    sk: "Táto konverzácia pokračuje v SDSMM",
    de: "Diese Unterhaltung geht in SDSMM weiter",
  },
  "superDuperSecureMessaging.openSwitched": { en: "Open", sk: "Otvoriť", de: "Öffnen" },
  "superDuperSecureMessaging.switchedWaiting": {
    en: "The invitation is in this conversation. The chat appears under SDSMM once the other person accepts it",
    sk: "Pozvánka je v tejto konverzácii. Chat sa objaví v SDSMM, keď ju druhá osoba prijme",
    de: "Die Einladung steht in dieser Unterhaltung. Der Chat erscheint unter SDSMM, sobald die andere Person sie annimmt",
  },
  "superDuperSecureMessaging.copyInvitation": { en: "Copy invitation", sk: "Kopírovať pozvánku", de: "Einladung kopieren" },
  "superDuperSecureMessaging.matrixInvitation": {
    en: "{name} invites you to SDSMM (super duper secure messaging mode). Open Chat > SDSMM > Use an invitation and paste: {link}\n{join}",
    sk: "{name} vás pozýva do SDSMM (super duper bezpečný režim správ). Otvorte Chat > SDSMM > Použiť pozvánku a vložte: {link}\n{join}",
    de: "{name} lädt dich zu SDSMM ein (super-duper-sicherer Nachrichtenmodus). Öffne Chat > SDSMM > Einladung verwenden und füge ein: {link}\n{join}",
  },
  "superDuperSecureMessaging.reason.tax": {
    en: "This looks like it contains tax details",
    sk: "Zdá sa, že obsahuje daňové údaje",
    de: "Das sieht nach Steuerangaben aus",
  },
  "superDuperSecureMessaging.reason.finance": {
    en: "This looks like it contains banking or salary details",
    sk: "Zdá sa, že obsahuje bankové údaje alebo údaje o mzde",
    de: "Das sieht nach Bank- oder Gehaltsdaten aus",
  },
  "superDuperSecureMessaging.reason.personal": {
    en: "This looks like it contains personal data (ID numbers, addresses, birth dates)",
    sk: "Zdá sa, že obsahuje osobné údaje (čísla dokladov, adresy, dátumy narodenia)",
    de: "Das sieht nach persönlichen Daten aus (Ausweisnummern, Adressen, Geburtsdaten)",
  },
  "superDuperSecureMessaging.reason.employment": {
    en: "This looks like it is about employment or HR records",
    sk: "Zdá sa, že ide o zamestnanie alebo personálne záznamy",
    de: "Das sieht nach Arbeitsplatz- oder Personalakten aus",
  },
  "superDuperSecureMessaging.reason.health": {
    en: "This looks like it contains health data",
    sk: "Zdá sa, že obsahuje zdravotné údaje",
    de: "Das sieht nach Gesundheitsdaten aus",
  },
  "superDuperSecureMessaging.reason.credentials": {
    en: "This looks like it contains a password or login",
    sk: "Zdá sa, že obsahuje heslo alebo prihlasovacie údaje",
    de: "Das sieht nach einem Passwort oder Login aus",
  },
  "superDuperSecureMessaging.reason.legal": {
    en: "This looks legally confidential (e.g. NDA, health data, legal advice, criminal records or family matters)",
    sk: "Zdá sa byť právne dôverné (napr. NDA, zdravotné údaje, právne poradenstvo, súdne osobné záznamy alebo rodinné záležitosti)",
    de: "Das sieht rechtlich vertraulich aus (z. B. NDA, Gesundheitsdaten, Rechtsberatung, Strafregister oder Familiensachen)",
  },
  "superDuperSecureMessaging.newGroup": { en: "New group", sk: "Nová skupina", de: "Neue Gruppe" },
  "superDuperSecureMessaging.newGroupLead": {
    en: "Name the group. You get a link to share; whoever opens it joins the group.",
    sk: "Pomenujte skupinu. Dostanete odkaz na zdieľanie; kto ho otvorí, pridá sa do skupiny.",
    de: "Gib der Gruppe einen Namen. Du bekommst einen Link zum Teilen; wer ihn öffnet, tritt der Gruppe bei.",
  },
  "superDuperSecureMessaging.groupName": { en: "Group name", sk: "Názov skupiny", de: "Gruppenname" },
  "superDuperSecureMessaging.makeGroup": { en: "Make group", sk: "Vytvoriť skupinu", de: "Gruppe erstellen" },
  "superDuperSecureMessaging.groupLinkLead": {
    en: "The group is ready. Share this link or QR code with the people you want in it.",
    sk: "Skupina je pripravená. Pošlite tento odkaz alebo QR kód ľuďom, ktorých v nej chcete mať.",
    de: "Die Gruppe ist bereit. Teile diesen Link oder QR-Code mit den Leuten, die dabei sein sollen.",
  },
  "superDuperSecureMessaging.you": { en: "You", sk: "Vy", de: "Du" },
});
