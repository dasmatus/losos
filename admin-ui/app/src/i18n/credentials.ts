import { defineMessages } from "./define";

/* The Credentials pane (screens/settings/pane-credentials.tsx): every secret
 * the box keeps, sealed to this box, listed without its value. The pane's
 * name, summary and search words live under settings.panes.credentials.*
 * with the other panes'. */

export default defineMessages({
  "credentials.loading": {
    en: "Loading the credentials…",
    sk: "Načítavam prihlasovacie údaje…",
    de: "Lade die Zugangsdaten…",
  },
  "credentials.unavailable": {
    en: "This box does not keep its credentials in a credential store yet.",
    sk: "Toto zariadenie zatiaľ neuchováva prihlasovacie údaje v úložisku údajov.",
    de: "Diese Box bewahrt ihre Zugangsdaten noch nicht in einem Zugangsdatenspeicher auf.",
  },
  "credentials.failed": {
    en: "Could not load the credentials.",
    sk: "Prihlasovacie údaje sa nepodarilo načítať.",
    de: "Die Zugangsdaten konnten nicht geladen werden.",
  },
  "credentials.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },

  // ── What they are sealed to ─────────────────────────────────────────────
  "credentials.seal.title": { en: "Sealed to this box", sk: "Zapečatené pre toto zariadenie", de: "An diese Box gebunden" },
  "credentials.seal.tpm": {
    en: "Sealed to this box's TPM",
    sk: "Zapečatené čipom TPM tohto zariadenia",
    de: "Mit dem TPM dieser Box versiegelt",
  },
  "credentials.seal.tpmDetail": {
    en: "{count} secrets, each encrypted with a key that never leaves the chip. A copy of the disk opens none of them anywhere else.",
    sk: "Tajomstvá: {count}. Každé je zašifrované kľúčom, ktorý nikdy neopustí čip. Kópia disku žiadne z nich inde neotvorí.",
    de: "{count} Geheimnisse, jedes mit einem Schlüssel verschlüsselt, der den Chip nie verlässt. Eine Kopie der Festplatte öffnet woanders keines davon.",
  },
  "credentials.seal.host": {
    en: "Sealed with this box's own key",
    sk: "Zapečatené vlastným kľúčom zariadenia",
    de: "Mit dem eigenen Schlüssel dieser Box versiegelt",
  },
  "credentials.seal.hostDetail": {
    en: "{count} secrets, each encrypted with a key only the system can read. This box has no TPM, so that key is on the same disk.",
    sk: "Tajomstvá: {count}. Každé je zašifrované kľúčom, ktorý prečíta iba systém. Toto zariadenie nemá TPM, takže kľúč je na tom istom disku.",
    de: "{count} Geheimnisse, jedes mit einem Schlüssel verschlüsselt, den nur das System lesen kann. Diese Box hat kein TPM, daher liegt der Schlüssel auf derselben Festplatte.",
  },
  "credentials.seal.caption": {
    en: "Each service gets only its own secrets, opened in memory as it starts. No value is ever shown here.",
    sk: "Každá služba dostane iba svoje tajomstvá, otvorené v pamäti pri spustení. Žiadna hodnota sa tu nikdy nezobrazí.",
    de: "Jeder Dienst bekommt nur seine eigenen Geheimnisse, beim Start im Arbeitsspeicher geöffnet. Hier wird nie ein Wert angezeigt.",
  },
  "credentials.seal.more": { en: "How it works", sk: "Ako to funguje", de: "So funktioniert es" },

  // ── Badges and facts ────────────────────────────────────────────────────
  "credentials.badge.tpm": { en: "TPM", sk: "TPM", de: "TPM" },
  "credentials.badge.host": { en: "Box key", sk: "Kľúč zariadenia", de: "Box-Schlüssel" },
  "credentials.badge.box": { en: "Made by the box", sk: "Vytvorilo zariadenie", de: "Von der Box erzeugt" },
  "credentials.badge.owner": { en: "Set by you", sk: "Nastavili ste vy", de: "Von dir gesetzt" },
  "credentials.badge.notSet": { en: "Not set", sk: "Nenastavené", de: "Nicht gesetzt" },
  "credentials.badge.adopted": {
    en: "Moved from a plain file",
    sk: "Presunuté z otvoreného súboru",
    de: "Aus einer Klartextdatei übernommen",
  },
  "credentials.badge.remade": {
    en: "Made again at boot",
    sk: "Pri štarte vytvorené znova",
    de: "Beim Start neu erzeugt",
  },
  "credentials.changed": { en: "Changed {date}", sk: "Zmenené {date}", de: "Geändert am {date}" },
  "credentials.readBy": { en: "Read by {units}", sk: "Číta {units}", de: "Gelesen von {units}" },
  "credentials.change": { en: "Change", sk: "Zmeniť", de: "Ändern" },
  "credentials.setUp": { en: "Set up", sk: "Nastaviť", de: "Einrichten" },

  // ── A new value ─────────────────────────────────────────────────────────
  "credentials.rotate.button": { en: "Make new", sk: "Vytvoriť nový", de: "Neu erzeugen" },
  "credentials.rotate.title": {
    en: "Make a new value for {name}?",
    sk: "Vytvoriť nový údaj: {name}?",
    de: "Neu erzeugen: {name}?",
  },
  "credentials.rotate.effect": {
    en: "The box makes a new value, seals it and restarts what reads it.",
    sk: "Zariadenie vytvorí novú hodnotu, zapečatí ju a reštartuje to, čo ju číta.",
    de: "Die Box erzeugt einen neuen Wert, versiegelt ihn und startet neu, was ihn liest.",
  },
  "credentials.rotate.keep": { en: "Keep it", sk: "Ponechať", de: "Behalten" },
  "credentials.rotate.confirm": { en: "Make a new one", sk: "Vytvoriť nový", de: "Neu erzeugen" },
  "credentials.rotated": {
    en: "Made a new value for {name}.",
    sk: "Vytvorený nový údaj: {name}.",
    de: "Neu erzeugt: {name}.",
  },
  "credentials.rotateFailed": {
    en: "The new value could not be made.",
    sk: "Novú hodnotu sa nepodarilo vytvoriť.",
    de: "Der neue Wert konnte nicht erzeugt werden.",
  },

  // ── The groups ──────────────────────────────────────────────────────────
  "credentials.app.admin": { en: "This box", sk: "Toto zariadenie", de: "Diese Box" },
  "credentials.app.login": { en: "LosOS Login", sk: "LosOS Login", de: "LosOS Login" },
  "credentials.app.mail": { en: "LosOS Mail", sk: "LosOS Mail", de: "LosOS Mail" },
  "credentials.app.backup": { en: "Backups", sk: "Zálohy", de: "Sicherungen" },
  "credentials.app.market": { en: "Market", sk: "Trh", de: "Markt" },
  "credentials.app.mesh": { en: "Mesh", sk: "Mesh", de: "Mesh" },

  // ── Each credential ─────────────────────────────────────────────────────
  "credentials.name.adminToken.title": { en: "Spare key", sk: "Náhradný kľúč", de: "Ersatzschlüssel" },
  "credentials.name.adminToken.detail": {
    en: "Opens the admin pages when LosOS Login cannot. You saw it once, when you set up the box.",
    sk: "Otvorí stránky správy, keď LosOS Login nemôže. Videli ste ho raz, pri nastavení zariadenia.",
    de: "Öffnet die Verwaltung, wenn LosOS Login es nicht kann. Du hast ihn einmal gesehen, beim Einrichten der Box.",
  },
  "credentials.name.adminToken.rotate": {
    en: "The spare key you wrote down stops working.",
    sk: "Náhradný kľúč, ktorý ste si zapísali, prestane fungovať.",
    de: "Der Ersatzschlüssel, den du dir notiert hast, funktioniert dann nicht mehr.",
  },
  "credentials.name.autheliaStorage.title": {
    en: "Older second factors",
    sk: "Staršie druhé faktory",
    de: "Ältere zweite Faktoren",
  },
  "credentials.name.autheliaStorage.detail": {
    en: "Opens what an older LosOS Login kept, for moving second factors over once.",
    sk: "Otvára to, čo uchovával starší LosOS Login, aby sa druhé faktory raz preniesli.",
    de: "Öffnet, was ein älteres LosOS Login aufbewahrt hat, um zweite Faktoren einmal zu übernehmen.",
  },
  "credentials.name.autheliaStorage.rotate": {
    en: "Second factors not moved over yet would be lost.",
    sk: "Druhé faktory, ktoré sa ešte nepreniesli, by sa stratili.",
    de: "Zweite Faktoren, die noch nicht übernommen wurden, gingen verloren.",
  },
  "credentials.name.loginFactorKey.title": {
    en: "Authenticator apps",
    sk: "Overovacie aplikácie",
    de: "Authenticator-Apps",
  },
  "credentials.name.loginFactorKey.detail": {
    en: "Seals the authenticator app secrets LosOS Login keeps.",
    sk: "Pečatí tajomstvá overovacích aplikácií, ktoré uchováva LosOS Login.",
    de: "Versiegelt die Geheimnisse der Authenticator-Apps, die LosOS Login aufbewahrt.",
  },
  "credentials.name.loginFactorKey.rotate": {
    en: "Everyone's authenticator apps would stop working and have to be added again.",
    sk: "Overovacie aplikácie všetkých by prestali fungovať a museli by sa pridať znova.",
    de: "Die Authenticator-Apps aller würden nicht mehr funktionieren und müssten neu hinzugefügt werden.",
  },
  "credentials.name.mailMaster.title": { en: "Mail access", sk: "Prístup k pošte", de: "Mail-Zugang" },
  "credentials.name.mailMaster.detail": {
    en: "Lets the box open each person's mailbox for them, once they are signed in.",
    sk: "Umožňuje zariadeniu otvoriť každému jeho schránku, keď je prihlásený.",
    de: "Damit öffnet die Box jeder Person ihr Postfach, sobald sie angemeldet ist.",
  },
  "credentials.name.mailMaster.rotate": {
    en: "LosOS Mail and the admin pages restart.",
    sk: "LosOS Mail a stránky správy sa reštartujú.",
    de: "LosOS Mail und die Verwaltung starten neu.",
  },
  "credentials.name.marketEscrowKey.title": {
    en: "Escrow key",
    sk: "Kľúč úschovy",
    de: "Treuhandschlüssel",
  },
  "credentials.name.marketEscrowKey.detail": {
    en: "Agrees, with the edge, to pay out what this box sold and to give back what it bought. Without it a held payment waits for its deadline.",
    sk: "Spolu s edge súhlasí s vyplatením toho, čo zariadenie predalo, a s vrátením toho, čo kúpilo. Bez neho držaná platba čaká na svoj termín.",
    de: "Stimmt zusammen mit der Edge zu, dass Verkauftes ausgezahlt und Gekauftes zurückgegeben wird. Ohne ihn wartet eine gehaltene Zahlung auf ihre Frist.",
  },
  "credentials.name.marketEscrowKey.rotate": {
    en: "Payments still held keep waiting on the old key.",
    sk: "Platby, ktoré sú ešte držané, ďalej čakajú na starý kľúč.",
    de: "Noch gehaltene Zahlungen warten weiter auf den alten Schlüssel.",
  },
  "credentials.name.meshConfigKey.title": {
    en: "Mesh signing key",
    sk: "Podpisový kľúč siete",
    de: "Signaturschlüssel des Mesh",
  },
  "credentials.name.meshConfigKey.detail": {
    en: "Signs every configuration this box pushes to the mesh's mirror. The other boxes take a configuration only when a key they trust signed it.",
    sk: "Podpisuje každú konfiguráciu, ktorú zariadenie pošle do zrkadla siete. Ostatné zariadenia prevezmú konfiguráciu, len keď ju podpísal kľúč, ktorému dôverujú.",
    de: "Signiert jede Konfiguration, die diese Box an den Spiegel des Mesh schickt. Die anderen Boxen übernehmen eine Konfiguration nur, wenn ein Schlüssel sie signiert hat, dem sie vertrauen.",
  },
  "credentials.name.meshConfigKey.rotate": {
    en: "The other boxes refuse this box's configuration until you enrol its new key.",
    sk: "Ostatné zariadenia odmietajú konfiguráciu tohto zariadenia, kým nezaregistrujete jeho nový kľúč.",
    de: "Die anderen Boxen lehnen die Konfiguration dieser Box ab, bis du ihren neuen Schlüssel einträgst.",
  },
  "credentials.name.backupBucket.title": {
    en: "Bucket keys",
    sk: "Kľúče úložiska",
    de: "Bucket-Schlüssel",
  },
  "credentials.name.backupBucket.detail": {
    en: "The access key and secret of the bucket backups go to. You set them on the Backup pane.",
    sk: "Prístupový kľúč a tajomstvo úložiska, kam idú zálohy. Nastavujete ich v časti Záloha.",
    de: "Zugriffsschlüssel und Geheimnis des Buckets, in den die Sicherungen gehen. Du setzt sie im Bereich Sicherung.",
  },
  "credentials.name.backupBucket.rotate": {
    en: "Change them on the Backup pane.",
    sk: "Zmeňte ich v časti Záloha.",
    de: "Ändere sie im Bereich Sicherung.",
  },
  "credentials.name.oidcLososd.title": {
    en: "Admin pages' own key",
    sk: "Vlastný kľúč stránok správy",
    de: "Eigener Schlüssel der Verwaltung",
  },
  "credentials.name.oidcLososd.detail": {
    en: "How the admin pages ask LosOS Login whether a companion's token is still good. Made again on its own when needed.",
    sk: "Ním sa stránky správy pýtajú LosOS Login, či je token pomocníka ešte platný. V prípade potreby sa vytvorí znova sám.",
    de: "Damit fragt die Verwaltung LosOS Login, ob das Token eines Begleiters noch gilt. Wird bei Bedarf von selbst neu erzeugt.",
  },
  "credentials.name.oidcLososd.rotate": {
    en: "The admin pages restart.",
    sk: "Stránky správy sa reštartujú.",
    de: "Die Verwaltung startet neu.",
  },
});
