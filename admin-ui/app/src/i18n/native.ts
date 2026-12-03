import { defineMessages } from "./define";

/* The LosOS app (admin-ui/app/src/native, the Tauri shell in src-tauri). */

export default defineMessages({
  "native.connect.title": { en: "Connect to your box", sk: "Pripojte sa k zariadeniu", de: "Mit deiner Box verbinden" },
  "native.connect.detail": {
    en: "Type the address you open the box's web UI at. You sign in with LosOS Login, as in the terminal client.",
    sk: "Zadajte adresu, na ktorej otvárate webové rozhranie zariadenia. Prihlásite sa cez LosOS Login, ako v termináli.",
    de: "Gib die Adresse ein, unter der du die Weboberfläche der Box öffnest. Du meldest dich mit LosOS Login an, wie im Terminal.",
  },
  "native.connect.address": { en: "Box address", sk: "Adresa zariadenia", de: "Adresse der Box" },
  "native.connect.go": { en: "Continue", sk: "Pokračovať", de: "Weiter" },
  "native.connect.asking": { en: "Asking the box…", sk: "Pýtam sa zariadenia…", de: "Frage die Box …" },
  "native.cert.title": { en: "Check the certificate", sk: "Skontrolujte certifikát", de: "Zertifikat prüfen" },
  "native.cert.detail": {
    en: "{url} shows its own certificate. Compare this fingerprint with the one under Access on the box's web UI.",
    sk: "{url} ukazuje vlastný certifikát. Porovnajte tento odtlačok s tým v časti Prístup vo webovom rozhraní zariadenia.",
    de: "{url} zeigt ein eigenes Zertifikat. Vergleiche diesen Fingerabdruck mit dem unter Zugriff in der Weboberfläche der Box.",
  },
  "native.cert.same": { en: "They match", sk: "Zhodujú sa", de: "Sie stimmen überein" },
  "native.cert.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "native.signIn.title": { en: "Approve the app", sk: "Schváľte aplikáciu", de: "App bestätigen" },
  "native.signIn.detail": {
    en: "Open the link, sign in as you always do and approve LosOS terminal. The code is {code}.",
    sk: "Otvorte odkaz, prihláste sa ako vždy a schváľte LosOS terminal. Kód je {code}.",
    de: "Öffne den Link, melde dich wie immer an und bestätige LosOS terminal. Der Code ist {code}.",
  },
  "native.signIn.open": { en: "Open the link", sk: "Otvoriť odkaz", de: "Link öffnen" },
  "native.signIn.waiting": { en: "Waiting for your approval…", sk: "Čakám na schválenie…", de: "Warte auf deine Bestätigung …" },
  "native.tab.overview": { en: "Your box", sk: "Vaše zariadenie", de: "Deine Box" },
  "native.tab.storage": { en: "Storage", sk: "Úložisko", de: "Speicher" },
  "native.tab.appearance": { en: "Appearance", sk: "Vzhľad", de: "Darstellung" },
  "native.health.asking": { en: "Asking…", sk: "Pýtam sa…", de: "Frage …" },
  "native.health.ok": { en: "Answering", sk: "Odpovedá", de: "Antwortet" },
  "native.health.down": { en: "Not answering", sk: "Neodpovedá", de: "Antwortet nicht" },
  "native.health.failed": { en: "Box unreachable: {reason}", sk: "Zariadenie je nedostupné: {reason}", de: "Box nicht erreichbar: {reason}" },
  "native.status.building": { en: "Applying changes", sk: "Uplatňujem zmeny", de: "Änderungen werden angewendet" },
  "native.status.failed": { en: "The last change failed", sk: "Posledná zmena zlyhala", de: "Die letzte Änderung ist fehlgeschlagen" },
  "native.storage.none": { en: "The disk has no size to report yet.", sk: "Disk zatiaľ nehlási veľkosť.", de: "Die Platte meldet noch keine Größe." },
  "native.storage.used": { en: "{used} used of {total}", sk: "Využité {used} z {total}", de: "{used} von {total} belegt" },
  "native.glass.title": { en: "Liquid Glass", sk: "Liquid Glass", de: "Liquid Glass" },
  "native.glass.detail": {
    en: "How much the glass blurs what is behind it. Kept on this device only.",
    sk: "Ako veľmi sklo rozmazáva to, čo je za ním. Uložené len v tomto zariadení.",
    de: "Wie stark das Glas verwischt, was dahinter liegt. Nur auf diesem Gerät gespeichert.",
  },
  "native.glass.label": { en: "Liquid Glass, {percent}%", sk: "Liquid Glass, {percent} %", de: "Liquid Glass, {percent} %" },
  "native.signOut": { en: "Sign out", sk: "Odhlásiť sa", de: "Abmelden" },
  "native.notApp": {
    en: "This page is the LosOS app's own and only works inside the app.",
    sk: "Táto stránka patrí aplikácii LosOS a funguje len v nej.",
    de: "Diese Seite gehört zur LosOS-App und funktioniert nur in ihr.",
  },
});
