/* The first-time setup of an edge gateway (src/manage/setup/). The names of
 * the fields and buttons it shares with a box's setup are in wizard.ts. */

import { defineMessages } from "./define";

export default defineMessages({
  "gatewaySetup.code.title": {
    en: "Type the code from the gateway's screen",
    sk: "Napíšte kód z obrazovky gateway",
    de: "Tippe den Code vom Bildschirm des Gateways ab",
  },
  "gatewaySetup.code.lead": {
    en: "This edge gateway has no administrator yet. Its screen shows a code of eight characters. Only someone who can read it can set the gateway up.",
    sk: "Tento edge gateway ešte nemá administrátora. Na obrazovke ukazuje kód s ôsmimi znakmi. Nastaviť ho môže len ten, kto kód prečíta.",
    de: "Dieses Edge-Gateway hat noch keinen Administrator. Sein Bildschirm zeigt einen Code aus acht Zeichen. Nur wer ihn lesen kann, kann das Gateway einrichten.",
  },
  "gatewaySetup.code.label": { en: "Setup code", sk: "Kód na nastavenie", de: "Einrichtungscode" },
  "gatewaySetup.code.file": {
    en: "An edge without a screen keeps the code in the file /var/lib/losos-registrar/setup-code.",
    sk: "Edge bez obrazovky má kód v súbore /var/lib/losos-registrar/setup-code.",
    de: "Ein Edge ohne Bildschirm hat den Code in der Datei /var/lib/losos-registrar/setup-code.",
  },
  "gatewaySetup.code.wrong": {
    en: "That is not the code. Type the eight characters as the screen shows them.",
    sk: "To nie je ten kód. Napíšte osem znakov tak, ako ich ukazuje obrazovka.",
    de: "Das ist nicht der Code. Tippe die acht Zeichen so ab, wie der Bildschirm sie zeigt.",
  },
  "gatewaySetup.banned": {
    en: "Too many wrong tries. Wait five minutes.",
    sk: "Priveľa nesprávnych pokusov. Počkajte päť minút.",
    de: "Zu viele falsche Versuche. Warte fünf Minuten.",
  },
  "gatewaySetup.taken": {
    en: "Someone has just set this edge gateway up. If it was nobody you know, sign in with the manage key on its screen and remove that administrator.",
    sk: "Niekto práve nastavil tento edge gateway. Ak to nebol nikto známy, prihláste sa kľúčom na správu z jeho obrazovky a toho administrátora odoberte.",
    de: "Jemand hat dieses Edge-Gateway gerade eingerichtet. Wenn du nicht weißt, wer es war, melde dich mit dem Verwaltungsschlüssel von seinem Bildschirm an und entferne diesen Administrator.",
  },
  "gatewaySetup.admin.title": {
    en: "Who runs this gateway?",
    sk: "Kto spravuje tento gateway?",
    de: "Wer verwaltet dieses Gateway?",
  },
  "gatewaySetup.admin.lead": {
    en: "This name and password open the gateway's page. It can change the settings of every box that joins. You can add more administrators later.",
    sk: "Toto meno a heslo otvárajú stránku gateway. Tá môže meniť nastavenia každého zariadenia, ktoré sa pripojí. Ďalších administrátorov môžete pridať neskôr.",
    de: "Dieser Name und dieses Passwort öffnen die Seite des Gateways. Sie kann die Einstellungen jeder Box ändern, die beitritt. Weitere Administratoren kannst du später hinzufügen.",
  },
  "gatewaySetup.app.title": {
    en: "Add it to your authenticator app",
    sk: "Pridajte ho do overovacej aplikácie",
    de: "Füge es deiner Authenticator-App hinzu",
  },
  "gatewaySetup.app.lead": {
    en: "Scan this with the app on your phone, then type the six digits it shows. You need a new code each time you sign in.",
    sk: "Naskenujte to aplikáciou v telefóne a napíšte šesť číslic, ktoré ukáže. Nový kód potrebujete pri každom prihlásení.",
    de: "Scanne das mit der App auf deinem Telefon und tippe die sechs Ziffern ein, die sie zeigt. Du brauchst bei jeder Anmeldung einen neuen Code.",
  },
  "gatewaySetup.app.wrong": {
    en: "That code is not right. Type the one the app shows now.",
    sk: "Ten kód nesedí. Napíšte ten, ktorý aplikácia ukazuje teraz.",
    de: "Dieser Code stimmt nicht. Tippe den ein, den die App jetzt zeigt.",
  },
  "gatewaySetup.app.late": {
    en: "More than ten minutes passed, so the gateway made a new picture. Scan this one.",
    sk: "Prešlo viac ako desať minút, preto gateway vytvoril nový obrázok. Naskenujte tento.",
    de: "Es sind mehr als zehn Minuten vergangen, deshalb hat das Gateway ein neues Bild erstellt. Scanne dieses.",
  },
  "gatewaySetup.key.title": {
    en: "Save the manage key",
    sk: "Uložte si kľúč na správu",
    de: "Speichere den Verwaltungsschlüssel",
  },
  "gatewaySetup.key.lead": {
    en: "The manage key opens this page without your password or phone. When you continue, your browser or password manager should offer to save it. Say yes, or print it.",
    sk: "Kľúč na správu otvára túto stránku bez vášho hesla a telefónu. Keď budete pokračovať, prehliadač alebo správca hesiel by mal ponúknuť, že ho uloží. Potvrďte to alebo kľúč vytlačte.",
    de: "Der Verwaltungsschlüssel öffnet diese Seite ohne dein Passwort und dein Telefon. Wenn du weitergehst, sollte dein Browser oder Passwortmanager anbieten, ihn zu speichern. Stimm zu oder druck ihn aus.",
  },
  "gatewaySetup.key.name": { en: "Saved as", sk: "Uloží sa ako", de: "Gespeichert als" },
  "gatewaySetup.key.show": { en: "Show", sk: "Ukázať", de: "Anzeigen" },
  "gatewaySetup.key.hide": { en: "Hide", sk: "Skryť", de: "Verbergen" },
  "gatewaySetup.key.save": { en: "Save and continue", sk: "Uložiť a pokračovať", de: "Speichern und weiter" },
  "gatewaySetup.key.sheetKey": {
    en: "Whoever has it can change every box behind this gateway.",
    sk: "Kto ho má, môže meniť každé zariadenie za týmto gateway.",
    de: "Wer ihn hat, kann jede Box hinter diesem Gateway ändern.",
  },
  "gatewaySetup.key.copied": { en: "Manage key copied", sk: "Kľúč na správu je skopírovaný", de: "Verwaltungsschlüssel kopiert" },
  "gatewaySetup.key.copiedBody": {
    en: "Paste it somewhere that is not on this gateway.",
    sk: "Vložte ho niekam mimo tohto gateway.",
    de: "Füge ihn an einem Ort ein, der nicht auf diesem Gateway liegt.",
  },
  "gatewaySetup.key.sheetTitle": {
    en: "Manage key of the edge gateway {name}",
    sk: "Kľúč na správu edge gateway {name}",
    de: "Verwaltungsschlüssel des Edge-Gateways {name}",
  },
  "gatewaySetup.key.sheetBody": {
    en: "Open {url} on the gateway's network, choose \"Use the manage key\" and paste this. It lets you in when nobody has the password or the phone any more.",
    sk: "Otvorte {url} v sieti tohto gateway, zvoľte „Použiť kľúč na správu“ a vložte ho. Pustí vás dnu, keď už nikto nemá heslo alebo telefón.",
    de: "Öffne {url} im Netzwerk des Gateways, wähle „Verwaltungsschlüssel verwenden“ und füge ihn ein. Er lässt dich hinein, wenn niemand mehr das Passwort oder das Telefon hat.",
  },
  "gatewaySetup.boxes.title": { en: "Connect your boxes", sk: "Pripojte svoje zariadenia", de: "Verbinde deine Boxen" },
  "gatewaySetup.boxes.lead": {
    en: "LosOS boxes on this network find the gateway by themselves. To let it manage one, open that box's Mesh page and press Connect beside this gateway.",
    sk: "Zariadenia LosOS v tejto sieti nájdu gateway samy. Ak ho má niektoré nechať spravovať, otvorte na ňom stránku Mesh a pri tomto gateway stlačte Pripojiť.",
    de: "LosOS-Boxen in diesem Netzwerk finden das Gateway von selbst. Damit es eine verwaltet, öffne auf ihr die Seite Mesh und drück neben diesem Gateway auf Verbinden.",
  },
  "gatewaySetup.boxes.label": { en: "Boxes here now", sk: "Zariadenia, ktoré sú tu teraz", de: "Boxen, die jetzt hier sind" },
  "gatewaySetup.boxes.none": {
    en: "None yet. You can finish now, and boxes can connect at any time.",
    sk: "Zatiaľ žiadne. Môžete skončiť aj teraz, zariadenia sa dajú pripojiť kedykoľvek.",
    de: "Noch keine. Du kannst jetzt abschließen, Boxen können sich jederzeit verbinden.",
  },
  "gatewaySetup.boxes.joined": { en: "Connected", sk: "Pripojené", de: "Verbunden" },
  "gatewaySetup.boxes.found": { en: "Found, press Connect on it", sk: "Nájdené, stlačte na ňom Pripojiť", de: "Gefunden, drück auf ihr Verbinden" },
  "gatewaySetup.finish": { en: "Open the gateway's page", sk: "Otvoriť stránku gateway", de: "Seite des Gateways öffnen" },
});
