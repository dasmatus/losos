import { defineMessages } from "./define";

/* Store: config sharing section (src/store/sharing-section.tsx). User
 * scope. A config — an assistant, a skill or an area from the Tag screen —
 * is shared either through a private Git repository of the owner's or as a
 * signed link with an expiry, and a share someone handed over is read and
 * applied.
 *
 * Nothing here names a container runtime, an orchestrator or any of their
 * nouns. "Repository" is the owner's Git repository, not how the box is
 * packaged. */
export default defineMessages({
  "storeSharing.title": { en: "Config sharing", sk: "Zdieľanie konfigurácie", de: "Konfigurationsfreigabe" },
  "storeSharing.intro": {
    en: "Share an assistant, a skill or an area from this box, or take one that was shared with you. Only the configuration travels: its name, instructions and clearance, never what it has read or said.",
    sk: "Zdieľajte asistenta, zručnosť alebo oblasť z tohto boxu, alebo prevezmite konfiguráciu, ktorú s vami niekto zdieľal. Cestuje len konfigurácia: názov, pokyny a oprávnenie, nikdy nie to, čo asistent čítal alebo povedal.",
    de: "Teile einen Assistenten, eine Fähigkeit oder einen Bereich von diesem Gerät oder übernimm eine geteilte Konfiguration. Es reist nur die Konfiguration: Name, Anweisungen und Freigabe, nie das, was gelesen oder gesagt wurde.",
  },

  /* ── Sharing a config ─────────────────────────────────────────────────── */
  "storeSharing.shareTitle": { en: "Share a config", sk: "Zdieľať konfiguráciu", de: "Konfiguration teilen" },
  "storeSharing.adminOnly": {
    en: "Sharing a config from this box is something only an administrator can do. You can still read a share someone handed you.",
    sk: "Zdieľať konfiguráciu z tohto boxu môže len správca. Stále si môžete prečítať zdieľanie, ktoré vám niekto poslal.",
    de: "Eine Konfiguration von diesem Gerät zu teilen ist nur Administratoren erlaubt. Du kannst weiterhin eine Freigabe lesen, die dir jemand gegeben hat.",
  },
  "storeSharing.shareCaption": {
    en: "A shared config carries the instructions but never raises anyone's clearance: whoever applies it still reads only what their own clearance allows.",
    sk: "Zdieľaná konfigurácia nesie pokyny, ale nikomu nezvýši oprávnenie: kto ju použije, stále číta len to, čo dovoľuje jeho vlastné oprávnenie.",
    de: "Eine geteilte Konfiguration enthält die Anweisungen, hebt aber niemandes Freigabe an: Wer sie übernimmt, liest weiterhin nur, was seine eigene Freigabe erlaubt.",
  },

  /* Category filter, on the shared ToggleGroup. */
  "storeSharing.filter.label": { en: "Config kind", sk: "Druh konfigurácie", de: "Art der Konfiguration" },
  "storeSharing.filter.all": { en: "All", sk: "Všetko", de: "Alle" },
  "storeSharing.filter.assistant": { en: "Assistants", sk: "Asistenti", de: "Assistenten" },
  "storeSharing.filter.skill": { en: "Skills", sk: "Zručnosti", de: "Fähigkeiten" },
  "storeSharing.filter.area": { en: "Areas", sk: "Oblasti", de: "Bereiche" },

  /* The config picker and its four states. */
  "storeSharing.config.label": { en: "Config", sk: "Konfigurácia", de: "Konfiguration" },
  "storeSharing.config.loading": {
    en: "Reading this box's configs…",
    sk: "Načítavam konfigurácie tohto boxu…",
    de: "Konfigurationen dieses Geräts werden gelesen…",
  },
  "storeSharing.config.failed": {
    en: "This box's configs could not be read.",
    sk: "Konfigurácie tohto boxu sa nepodarilo načítať.",
    de: "Die Konfigurationen dieses Geräts konnten nicht gelesen werden.",
  },
  "storeSharing.config.retry": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
  "storeSharing.config.fallback": {
    en: "Showing the catalogue's own shared configs instead.",
    sk: "Namiesto toho zobrazujem zdieľané konfigurácie z katalógu.",
    de: "Stattdessen werden die geteilten Konfigurationen aus dem Katalog gezeigt.",
  },
  "storeSharing.config.emptyTitle": { en: "Nothing to share yet", sk: "Zatiaľ nie je čo zdieľať", de: "Noch nichts zu teilen" },
  "storeSharing.config.emptyBody": {
    en: "Make an assistant, a skill or an area on the Tag screen first, then come back to share it.",
    sk: "Najprv vytvorte asistenta, zručnosť alebo oblasť na obrazovke Tag a potom sa vráťte sem.",
    de: "Erstelle zuerst einen Assistenten, eine Fähigkeit oder einen Bereich auf dem Tag-Bildschirm und komm dann hierher zurück.",
  },
  "storeSharing.config.origin.tag": { en: "From this box", sk: "Z tohto boxu", de: "Von diesem Gerät" },
  "storeSharing.config.origin.catalogue": { en: "From the catalogue", sk: "Z katalógu", de: "Aus dem Katalog" },
  "storeSharing.config.noDetail": {
    en: "No instructions written yet.",
    sk: "Zatiaľ bez pokynov.",
    de: "Noch keine Anweisungen hinterlegt.",
  },
  "storeSharing.config.noneInKind": {
    en: "Nothing of that kind is on this box to share yet — pick another kind, or make one on the Tag screen.",
    sk: "Na tomto boxe zatiaľ nie je čo z tohto druhu zdieľať — vyberte iný druh alebo ho vytvorte na obrazovke Tag.",
    de: "Von dieser Art ist auf diesem Gerät noch nichts zu teilen – wähle eine andere Art oder erstelle sie auf dem Tag-Bildschirm.",
  },

  /* The three clearances a config can carry, as a word beside its name. */
  "storeSharing.level.private": { en: "private", sk: "súkromné", de: "privat" },
  "storeSharing.level.internal": { en: "internal", sk: "interné", de: "intern" },
  "storeSharing.level.public": { en: "public", sk: "verejné", de: "öffentlich" },

  /* Share mode, on the shared ToggleGroup. */
  "storeSharing.mode.label": { en: "Share mode", sk: "Spôsob zdieľania", de: "Freigabeart" },
  "storeSharing.mode.repos": { en: "Private repository", sk: "Súkromný repozitár", de: "Privates Repository" },
  "storeSharing.mode.link": { en: "Signed link", sk: "Podpísaný odkaz", de: "Signierter Link" },
  "storeSharing.mode.reposDetail": {
    en: "Pushed to a private repository you name, the way the box keeps its own configuration.",
    sk: "Odošle sa do súkromného repozitára, ktorý určíte, tak ako box uchováva vlastnú konfiguráciu.",
    de: "Wird in ein privates Repository geschoben, das du angibst, so wie das Gerät seine eigene Konfiguration hält.",
  },
  "storeSharing.mode.linkDetail": {
    en: "Anyone holding the link can read the config until it expires.",
    sk: "Ktokoľvek s odkazom môže konfiguráciu čítať, kým nevyprší.",
    de: "Wer den Link hat, kann die Konfiguration lesen, bis sie abläuft.",
  },

  /* The repository address, for mode "git". */
  "storeSharing.repo.label": { en: "Repository", sk: "Repozitár", de: "Repository" },
  "storeSharing.repo.placeholder": {
    en: "https://git.example.org/you/assistant-config.git",
    sk: "https://git.example.org/vy/assistant-config.git",
    de: "https://git.example.org/du/assistant-config.git",
  },
  "storeSharing.repo.invalid": {
    en: "Enter a repository address: https://, ssh:// or git@host:path.",
    sk: "Zadajte adresu repozitára: https://, ssh:// alebo git@host:cesta.",
    de: "Gib eine Repository-Adresse an: https://, ssh:// oder git@host:pfad.",
  },
  "storeSharing.repo.hint": {
    en: "The repository must already exist and this box must be able to push to it.",
    sk: "Repozitár musí už existovať a tento box doň musí vedieť odosielať.",
    de: "Das Repository muss bereits existieren und dieses Gerät muss dorthin schieben können.",
  },

  /* The link's lifetime, for mode "link". */
  "storeSharing.expiry.label": { en: "Link expires", sk: "Odkaz vyprší", de: "Link läuft ab" },
  "storeSharing.expiry.day": { en: "In a day", sk: "O deň", de: "In einem Tag" },
  "storeSharing.expiry.week": { en: "In a week", sk: "O týždeň", de: "In einer Woche" },
  "storeSharing.expiry.month": { en: "In a month", sk: "O mesiac", de: "In einem Monat" },
  "storeSharing.expiry.never": { en: "Never", sk: "Nikdy", de: "Nie" },
  "storeSharing.expiry.hint": {
    en: "A link that never expires stays readable by anyone who ever held it.",
    sk: "Odkaz, ktorý nikdy nevyprší, zostane čitateľný pre každého, kto ho mal.",
    de: "Ein Link ohne Ablauf bleibt für alle lesbar, die ihn je hatten.",
  },

  "storeSharing.create": { en: "Create share", sk: "Vytvoriť zdieľanie", de: "Freigabe erstellen" },
  "storeSharing.creating": { en: "Creating…", sk: "Vytváram…", de: "Wird erstellt…" },
  "storeSharing.createFailed": {
    en: "The config could not be shared.",
    sk: "Konfiguráciu sa nepodarilo zdieľať.",
    de: "Die Konfiguration konnte nicht geteilt werden.",
  },

  /* What came back from the share; the value itself is copied from here. */
  "storeSharing.created.title": { en: "Share ready", sk: "Zdieľanie je hotové", de: "Freigabe bereit" },
  "storeSharing.created.repo": { en: "Repository", sk: "Repozitár", de: "Repository" },
  "storeSharing.created.link": { en: "Signed link", sk: "Podpísaný odkaz", de: "Signierter Link" },
  "storeSharing.created.token": { en: "Token", sk: "Token", de: "Token" },
  "storeSharing.created.expires": { en: "Expires {when}", sk: "Vyprší {when}", de: "Läuft ab am {when}" },
  "storeSharing.created.never": { en: "Never expires", sk: "Nikdy nevyprší", de: "Läuft nicht ab" },
  "storeSharing.copy": { en: "Copy {what}", sk: "Kopírovať {what}", de: "{what} kopieren" },
  "storeSharing.copied": { en: "Copied", sk: "Skopírované", de: "Kopiert" },
  "storeSharing.copyFailed": { en: "Could not copy", sk: "Nepodarilo sa skopírovať", de: "Kopieren fehlgeschlagen" },

  /* ── Importing a share someone handed over ────────────────────────────── */
  "storeSharing.import.title": { en: "Import a shared config", sk: "Importovať zdieľanú konfiguráciu", de: "Geteilte Konfiguration importieren" },
  "storeSharing.import.caption": {
    en: "Paste a share link, a token or the JSON you were given. Nothing is applied until you have read what it holds.",
    sk: "Vložte odkaz na zdieľanie, token alebo JSON, ktorý ste dostali. Nič sa nepoužije, kým si neprečítate, čo obsahuje.",
    de: "Füge einen Freigabe-Link, einen Token oder das erhaltene JSON ein. Nichts wird übernommen, bevor du gelesen hast, was darin steht.",
  },
  "storeSharing.import.label": { en: "Share link or token", sk: "Odkaz na zdieľanie alebo token", de: "Freigabe-Link oder Token" },
  "storeSharing.import.placeholder": {
    en: "https://…/share/… or the token",
    sk: "https://…/share/… alebo token",
    de: "https://…/share/… oder der Token",
  },
  "storeSharing.import.read": { en: "Read it", sk: "Načítať", de: "Lesen" },
  "storeSharing.import.reading": { en: "Reading…", sk: "Načítavam…", de: "Wird gelesen…" },
  "storeSharing.import.empty": {
    en: "Paste a share link or a token first.",
    sk: "Najprv vložte odkaz na zdieľanie alebo token.",
    de: "Füge zuerst einen Freigabe-Link oder einen Token ein.",
  },
  "storeSharing.import.invalid": {
    en: "That is not a share link, a token, or JSON holding one.",
    sk: "To nie je odkaz na zdieľanie, token ani JSON s ním.",
    de: "Das ist kein Freigabe-Link, kein Token und kein JSON damit.",
  },
  "storeSharing.import.failed": {
    en: "That share could not be read.",
    sk: "To zdieľanie sa nepodarilo načítať.",
    de: "Diese Freigabe konnte nicht gelesen werden.",
  },
  "storeSharing.import.previewTitle": { en: "What this share holds", sk: "Čo toto zdieľanie obsahuje", de: "Was diese Freigabe enthält" },
  "storeSharing.import.mode": { en: "Shared through", sk: "Zdieľané cez", de: "Geteilt über" },
  "storeSharing.import.created": { en: "Shared {when}", sk: "Zdieľané {when}", de: "Geteilt am {when}" },
  "storeSharing.import.expires": { en: "Expires {when}", sk: "Vyprší {when}", de: "Läuft ab am {when}" },
  "storeSharing.import.signature": { en: "Signature", sk: "Podpis", de: "Signatur" },
  "storeSharing.import.apply": { en: "Apply to this box", sk: "Použiť na tomto boxe", de: "Auf diesem Gerät übernehmen" },
  "storeSharing.import.applied": { en: "{name} imported", sk: "{name} importované", de: "{name} importiert" },
  "storeSharing.import.applyNote": {
    en: "Applying keeps the config here for now; this box cannot install a shared config yet.",
    sk: "Použitie zatiaľ konfiguráciu uchová tu; tento box zatiaľ nevie nainštalovať zdieľanú konfiguráciu.",
    de: "Beim Übernehmen bleibt die Konfiguration vorerst hier; dieses Gerät kann eine geteilte Konfiguration noch nicht installieren.",
  },
  "storeSharing.import.discard": { en: "Discard", sk: "Zahodiť", de: "Verwerfen" },

  /* ── Shares made or imported in this visit ────────────────────────────── */
  "storeSharing.list.title": { en: "Shares", sk: "Zdieľania", de: "Freigaben" },
  "storeSharing.list.emptyTitle": { en: "No shares yet", sk: "Zatiaľ žiadne zdieľania", de: "Noch keine Freigaben" },
  "storeSharing.list.emptyBody": {
    en: "A config you share or import appears here.",
    sk: "Konfigurácia, ktorú zdieľate alebo importujete, sa objaví tu.",
    de: "Eine Konfiguration, die du teilst oder importierst, erscheint hier.",
  },
  "storeSharing.list.localOnly": {
    en: "These are the shares this box currently holds.",
    sk: "Toto sú zdieľania, ktoré tento box práve drží.",
    de: "Das sind die Freigaben, die dieses Gerät derzeit hält.",
  },
  "storeSharing.list.revokeLocal": {
    en: "Revoking deletes the share on this box. A signed link then stops answering.",
    sk: "Odvolanie zdieľanie na tomto boxe zmaže. Podpísaný odkaz potom prestane odpovedať.",
    de: "Widerrufen löscht die Freigabe auf diesem Gerät. Ein signierter Link antwortet danach nicht mehr.",
  },
  "storeSharing.revoke": { en: "Revoke", sk: "Odvolať", de: "Widerrufen" },
  "storeSharing.revoked": { en: "{name} revoked", sk: "{name} odvolané", de: "{name} widerrufen" },
  "storeSharing.row.repo": { en: "Repository {name}", sk: "Repozitár {name}", de: "Repository {name}" },
  "storeSharing.row.created": { en: "Created {when}", sk: "Vytvorené {when}", de: "Erstellt am {when}" },
  "storeSharing.row.expires": { en: "Expires {when}", sk: "Vyprší {when}", de: "Läuft ab am {when}" },
  "storeSharing.row.neverExpires": { en: "Never expires", sk: "Nikdy nevyprší", de: "Läuft nicht ab" },
  "storeSharing.row.imported": { en: "Imported", sk: "Importované", de: "Importiert" },
  "storeSharing.row.shared": { en: "Shared", sk: "Zdieľané", de: "Geteilt" },
});
