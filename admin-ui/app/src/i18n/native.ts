import { defineMessages } from "./define";

/* The LosOS app (admin-ui/app/src/native, the Tauri shell in src-tauri). */

export default defineMessages({
  "native.connect.title": { en: "Connect to your box", sk: "Pripojte sa k zariadeniu", de: "Mit deiner Box verbinden" },
  "native.connect.detail": {
    en: "Type the address you open the box's web UI at. You sign in at LosOS Login in the LosOS app.",
    sk: "Zadajte adresu, na ktorej otvárate webové rozhranie zariadenia. Prihlásite sa v aplikácii LosOS cez LosOS Login.",
    de: "Gib die Adresse ein, unter der du die Weboberfläche der Box öffnest. Du meldest dich in der LosOS app mit LosOS Login an.",
  },
  "native.connect.address": { en: "Box address", sk: "Adresa zariadenia", de: "Adresse der Box" },
  "native.connect.go": { en: "Continue", sk: "Pokračovať", de: "Weiter" },
  "native.connect.asking": { en: "Asking the box…", sk: "Pýtam sa zariadenia…", de: "Frage die Box …" },
  "native.connect.boxes": { en: "Your boxes", sk: "Vaše zariadenia", de: "Deine Boxen" },
  "native.connect.saved": { en: "Signed in", sk: "Prihlásené", de: "Angemeldet" },
  "native.connect.savedOut": { en: "Saved, signed out", sk: "Uložené, odhlásené", de: "Gespeichert, abgemeldet" },
  "native.connect.nearby": { en: "On this network", sk: "V tejto sieti", de: "In diesem Netzwerk" },
  "native.connect.looking": { en: "Looking for boxes…", sk: "Hľadám zariadenia…", de: "Suche nach Boxen …" },
  "native.connect.none": {
    en: "No box answered on this network. Type its address instead.",
    sk: "V tejto sieti neodpovedalo žiadne zariadenie. Zadajte jeho adresu.",
    de: "In diesem Netzwerk hat keine Box geantwortet. Gib stattdessen ihre Adresse ein.",
  },
  "native.connect.again": { en: "Look again", sk: "Hľadať znova", de: "Erneut suchen" },
  "native.connect.found": { en: "Found on this network · {version}", sk: "Nájdené v tejto sieti · {version}", de: "In diesem Netzwerk gefunden · {version}" },
  "native.connect.foundPlain": { en: "Found on this network", sk: "Nájdené v tejto sieti", de: "In diesem Netzwerk gefunden" },
  "native.cert.title": { en: "Check the certificate", sk: "Skontrolujte certifikát", de: "Zertifikat prüfen" },
  "native.cert.detail": {
    en: "{url} shows its own certificate. Compare this fingerprint with the one under Access on the box's web UI.",
    sk: "{url} ukazuje vlastný certifikát. Porovnajte tento odtlačok s tým v časti Prístup vo webovom rozhraní zariadenia.",
    de: "{url} zeigt ein eigenes Zertifikat. Vergleiche diesen Fingerabdruck mit dem unter Zugriff in der Weboberfläche der Box.",
  },
  "native.cert.same": { en: "They match", sk: "Zhodujú sa", de: "Sie stimmen überein" },
  "native.cert.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "native.cert.changed": {
    en: "The certificate has changed. Check it before connecting.",
    sk: "Certifikát sa zmenil. Skontrolujte ho pred pripojením.",
    de: "Das Zertifikat hat sich geändert. Prüfe es, bevor du dich verbindest.",
  },
  "native.notApp": {
    en: "This page is the LosOS app's own and only works inside the app.",
    sk: "Táto stránka patrí aplikácii LosOS a funguje len v nej.",
    de: "Diese Seite gehört zur LosOS-App und funktioniert nur in ihr.",
  },
});
