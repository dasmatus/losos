import { defineMessages } from "./define";

/* The settings screen's frame: the sidebar and its panes list, the apply bar,
 * the form's validation and rebuild reports, the capacity meter, the compute
 * window sentence and the size/duration formatters. The panes' own content
 * lives in panes.ts.
 *
 * `settings.panes.<id>.keywords` are extra search words in that language,
 * space-separated. The English keywords stay in screens/settings/panes.ts and
 * are always searched too, so these only add, never replace. */

export default defineMessages({
  // ── Panes ─────────────────────────────────────────────────────────────────
  "settings.panes.storage.label": { en: "Storage", sk: "Úložisko", de: "Speicher" },
  "settings.panes.storage.summary": {
    en: "How much room this box has, what it is holding, and the space held back when it was set up.",
    sk: "Koľko miesta má toto zariadenie, čo uchováva a miesto, ktoré sa pri nastavení ponechalo v rezerve.",
    de: "Wie viel Platz diese Box hat, was sie aufbewahrt und welcher Platz bei der Einrichtung zurückgehalten wurde.",
  },
  "settings.panes.storage.keywords": {
    en: "",
    sk: "disk miesto kapacita zväčšiť rozšíriť rezerva plný",
    de: "Festplatte Platz Speicherplatz Kapazität vergrößern erweitern Reserve voll",
  },
  "settings.panes.mesh.label": { en: "Mesh", sk: "Mesh", de: "Mesh" },
  "settings.panes.mesh.summary": {
    en: "Joining other boxes, and the hours this one lends its spare capacity to them.",
    sk: "Pripojenie k iným zariadeniam a hodiny, počas ktorých im toto zariadenie požičiava svoj voľný výkon.",
    de: "Anderen Boxen beitreten und die Stunden, in denen diese Box ihnen ihre freie Kapazität verleiht.",
  },
  "settings.panes.mesh.keywords": {
    en: "",
    sk: "sieť zdieľať pripojiť výpočtový výkon okno hodiny spánok noc požičiavať ostatní",
    de: "teilen beitreten Rechenleistung Zeitfenster Stunden schlafen Nacht verleihen andere",
  },
  "settings.panes.market.label": { en: "Market", sk: "Trh", de: "Markt" },
  "settings.panes.market.summary": {
    en: "Share this box's disk with the mesh, get paid for the storage and compute you share, or buy some from other boxes.",
    sk: "Zdieľajte disk tohto zariadenia so sieťou mesh, nechajte si zaplatiť za úložisko a výpočtový výkon, ktoré zdieľate, alebo si kúpte od iných zariadení.",
    de: "Teile die Festplatte dieser Box mit dem Mesh, lass dir den Speicher und die Rechenleistung bezahlen, die du teilst, oder kauf welche von anderen Boxen.",
  },
  "settings.panes.market.keywords": {
    en: "",
    sk: "predaj kúpa platba peniaze stripe cena zárobok výplata objednávka zdieľať disk požičiavať záloha kópie",
    de: "verkaufen kaufen Zahlung Geld Stripe Preis verdienen Auszahlung Bestellung teilen Festplatte verleihen Backup Kopien",
  },
  "settings.panes.machines.label": { en: "Machines", sk: "Stroje", de: "Maschinen" },
  "settings.panes.machines.summary": {
    en: "Rent virtual machines on the mesh by the replica, from LosOS, common Linux and BSD systems or your own QCOW2 image, or host them on this box.",
    sk: "Prenajmite si virtuálne stroje v sieti mesh po replikách, s LosOS, bežnými systémami Linux a BSD alebo vlastným obrazom QCOW2, alebo ich hosťujte na tomto zariadení.",
    de: "Miete virtuelle Maschinen im Mesh pro Replikat, mit LosOS, gängigen Linux- und BSD-Systemen oder deinem eigenen QCOW2-Image, oder betreibe sie auf dieser Box.",
  },
  "settings.panes.machines.keywords": {
    en: "",
    sk: "virtuálny stroj virtuálne stroje obraz replika server prenájom hosťovať",
    de: "virtuelle Maschine Maschinen Image Replikat Server mieten hosten",
  },
  "settings.panes.apps.label": { en: "Apps", sk: "Aplikácie", de: "Apps" },
  "settings.panes.apps.summary": {
    en: "The apps this box runs, how each one runs, and where to look for more.",
    sk: "Aplikácie, ktoré toto zariadenie spúšťa, ako každá z nich beží a kde hľadať ďalšie.",
    de: "Die Apps, die auf dieser Box laufen, wie jede davon läuft und wo du weitere findest.",
  },
  "settings.panes.apps.keywords": {
    en: "",
    sk: "aplikácia súbory kód inštalovať hľadať pridať katalóg jazyk telefón zdieľanie odkaz heslo platnosť kvóta miesto kôš verzie prihlásenie súkromný repozitár e-mail správa",
    de: "App Dateien Code installieren suchen hinzufügen Katalog Sprache Telefon Teilen Link Passwort Ablauf Kontingent Speicher Papierkorb Versionen Anmeldung privat Repository E-Mail Verwaltung",
  },
  "settings.panes.statistics.label": { en: "Statistics", sk: "Štatistiky", de: "Statistik" },
  "settings.panes.statistics.summary": {
    en: "How much the apps on this box were asked for, how they answered and how quickly.",
    sk: "Koľko žiadostí dostali aplikácie na tomto zariadení, ako na ne odpovedali a ako rýchlo.",
    de: "Wie oft die Apps auf dieser Box aufgerufen wurden, wie sie geantwortet haben und wie schnell.",
  },
  "settings.panes.statistics.keywords": {
    en: "",
    sk: "návštevnosť žiadosti návštevy chyby prenos rýchlosť odozva",
    de: "Verkehr Anfragen Aufrufe Fehler Datenmenge Geschwindigkeit Antwortzeit",
  },
  "settings.panes.network.label": { en: "Network", sk: "Sieť", de: "Netzwerk" },
  "settings.panes.network.summary": {
    en: "The name this box answers to, and how it is reached from outside your home.",
    sk: "Názov, na ktorý toto zariadenie odpovedá, a ako sa k nemu dostanete mimo domova.",
    de: "Der Name, auf den diese Box hört, und wie sie von außerhalb deines Zuhauses erreichbar ist.",
  },
  "settings.panes.network.keywords": {
    en: "",
    sk: "názov meno adresa certifikát port vzdialený prístup internet mimo domova",
    de: "Name Adresse Zertifikat Port Fernzugriff Internet außerhalb unterwegs",
  },
  "settings.panes.look.label": { en: "Look", sk: "Vzhľad", de: "Aussehen" },
  "settings.panes.look.summary": {
    en: "Your own picture behind every page, and widgets written by hand.",
    sk: "Váš vlastný obrázok za každou stránkou a widgety napísané ručne.",
    de: "Dein eigenes Bild hinter jeder Seite, und Widgets, von Hand geschrieben.",
  },
  "settings.panes.look.keywords": {
    en: "",
    sk: "vzhľad pozadie tapeta obrázok téma widget widgety vlastný kód prispôsobiť",
    de: "Aussehen Hintergrund Hintergrundbild Bild Thema Widget Widgets eigene Code anpassen",
  },
  "settings.panes.hardware.label": { en: "Hardware", sk: "Hardvér", de: "Hardware" },
  "settings.panes.hardware.summary": {
    en: "What this box is allowed to use inside itself.",
    sk: "Čo smie toto zariadenie používať zo svojho vlastného hardvéru.",
    de: "Was diese Box in ihrem Inneren benutzen darf.",
  },
  "settings.panes.hardware.keywords": {
    en: "",
    sk: "grafika grafická karta video procesor akcelerácia",
    de: "Grafik Grafikkarte Karte Video Prozessor Beschleunigung",
  },
  "settings.panes.security.label": { en: "Security", sk: "Zabezpečenie", de: "Sicherheit" },
  "settings.panes.security.summary": {
    en: "Four extra protections that are off by default, and what each one costs.",
    sk: "Štyri ďalšie ochrany, ktoré sú predvolene vypnuté, a čo každá z nich stojí.",
    de: "Vier zusätzliche Schutzmaßnahmen, die standardmäßig aus sind, und was jede davon kostet.",
  },
  "settings.panes.security.keywords": {
    en: "",
    sk: "bezpečnosť ochrana spevnenie pamäť procesor uzamknúť bezpečný",
    de: "Härtung härten Schutz Speicher Prozessor absichern sicher",
  },
  "settings.panes.credentials.label": {
    en: "Credentials",
    sk: "Prihlasovacie údaje",
    de: "Zugangsdaten",
  },
  "settings.panes.credentials.summary": {
    en: "Every secret this box keeps, sealed to it, and what each one is for.",
    sk: "Všetky tajomstvá, ktoré toto zariadenie uchováva, zapečatené preň, a na čo každé slúži.",
    de: "Jedes Geheimnis, das diese Box aufbewahrt, an sie gebunden, und wofür es da ist.",
  },
  "settings.panes.credentials.keywords": {
    en: "",
    sk: "heslo heslá tajomstvo kľúč token šifrovanie tpm zapečatené obnoviť vymeniť",
    de: "Passwort Passwörter Geheimnis Schlüssel Token Verschlüsselung TPM versiegelt erneuern wechseln",
  },
  "settings.panes.problems.label": { en: "Problems", sk: "Problémy", de: "Probleme" },
  "settings.panes.problems.summary": {
    en: "What went wrong on this box, and a report you can read before you send it.",
    sk: "Čo sa v tomto zariadení pokazilo a hlásenie, ktoré si prečítate pred odoslaním.",
    de: "Was auf dieser Box schiefging, und ein Bericht, den du vor dem Senden liest.",
  },
  "settings.panes.problems.keywords": {
    en: "",
    sk: "problém chyba pád spadol hlásenie nahlásiť pamäť zlyhanie",
    de: "Problem Fehler Absturz abgestürzt Bericht melden Speicher fehlgeschlagen",
  },
  "settings.panes.users.label": { en: "Users", sk: "Používatelia", de: "Benutzer" },
  "settings.panes.users.summary": {
    en: "Who can sign in to this box, and what each person can change.",
    sk: "Kto sa môže prihlásiť do tohto zariadenia a čo môže každý zmeniť.",
    de: "Wer sich an dieser Box anmelden kann und was jede Person ändern darf.",
  },
  "settings.panes.users.keywords": {
    en: "",
    sk: "používateľ používatelia ľudia osoba účet účty člen rodina tím pridať prihlásenie heslo správca oprávnenia skupiny",
    de: "Benutzer Nutzer Personen Person Konto Konten Mitglied Familie Team hinzufügen Anmeldung Passwort Administrator Rechte Gruppen",
  },
  "settings.panes.moderation.label": { en: "Moderation", sk: "Moderovanie", de: "Moderation" },
  "settings.panes.moderation.summary": {
    en: "Reports from people on this box, who is muted or suspended, and what moderators did.",
    sk: "Nahlásenia od ľudí na tomto zariadení, kto je stíšený alebo pozastavený a čo urobili moderátori.",
    de: "Meldungen von Personen auf dieser Box, wer stumm oder gesperrt ist und was Moderatoren getan haben.",
  },
  "settings.panes.moderation.keywords": {
    en: "",
    sk: "nahlásenie nahlásenia spam urážky stíšiť pozastaviť zablokovať karanténa záznam moderátor",
    de: "Meldung Meldungen Spam Beleidigung stummschalten sperren blockieren Quarantäne Protokoll Moderator",
  },
  "settings.panes.account.label": { en: "Your account", sk: "Váš účet", de: "Dein Konto" },
  "settings.panes.account.summary": {
    en: "Your name, email address, password and two-factor sign-in on LosOS Login.",
    sk: "Vaše meno, e-mailová adresa, heslo a dvojstupňové prihlásenie v LosOS Login.",
    de: "Dein Name, deine E-Mail-Adresse, dein Passwort und die Zwei-Faktor-Anmeldung bei LosOS Login.",
  },
  "settings.panes.account.keywords": {
    en: "",
    sk: "účet profil meno e-mail heslo dvojstupňové prihlásenie overovacia aplikácia prístupový kľúč kód",
    de: "Konto Profil Name E-Mail Passwort Zwei-Faktor Anmeldung Authenticator Passkey Sicherheitsschlüssel Code",
  },
  "settings.panes.access.label": {
    en: "Access tokens",
    sk: "Prístupové tokeny",
    de: "Zugriffstokens",
  },
  "settings.panes.access.summary": {
    en: "Tokens for the losos terminal client, tied to the GPG keys seeded at install.",
    sk: "Tokeny pre terminálového klienta losos, viazané na kľúče GPG vložené pri inštalácii.",
    de: "Tokens für den Terminal-Client losos, gebunden an die GPG-Schlüssel, die bei der Installation hinterlegt wurden.",
  },
  "settings.panes.access.keywords": {
    en: "",
    sk: "token tokeny prístup osobný kľúč terminál príkazový riadok konzola",
    de: "Token Tokens Zugriff Zugang persönlich Schlüssel Terminal Kommandozeile Konsole",
  },
  "settings.panes.tag.label": {
    en: "Assistants",
    sk: "Asistenti",
    de: "Assistenten",
  },
  "settings.panes.tag.summary": {
    en: "The assistants people tag in chat: your assistants, the visibility that says what they may read, and the skills they answer by.",
    sk: "Asistenti, ktorých si v chate označíte: vaši asistenti, viditeľnosť hovoriaca, čo môžu čítať, a zručnosti, ktorými odpovedajú.",
    de: "Die Assistenten, die Leute im Chat ansprechen: deine Assistenten, die Sichtbarkeit, die sagt, was sie lesen dürfen, und die Fähigkeiten, nach denen sie antworten.",
  },
  "settings.panes.tag.keywords": {
    en: "assistants ai bots visibility confidentiality privacy clearance skills",
    sk: "asistenti asistent boti viditeľnosť oprávnenie zručnosti",
    de: "Assistenten Assistent Bots Sichtbarkeit Vertraulichkeit Freigabe Fähigkeiten KI",
  },
  "settings.panes.ai.label": { en: "AI", sk: "AI", de: "KI" },
  "settings.panes.ai.summary": {
    en: "The master switch for every AI feature on this box, and each feature's own toggle. Only Ask AI in LosOS Office works today; the rest are experimental.",
    sk: "Hlavný vypínač každej funkcie AI na tomto zariadení a vlastný prepínač každej z nich. Dnes funguje iba Spýtať sa AI v LosOS Office; ostatné sú experimentálne.",
    de: "Der Hauptschalter für jede KI-Funktion auf dieser Box und der eigene Schalter jeder Funktion. Nur KI fragen in LosOS Office funktioniert heute; der Rest ist experimentell.",
  },
  "settings.panes.ai.keywords": {
    en: "ai ask office builder tag review issues experimental model ollama",
    sk: "ai spýtať sa office staviteľ tag recenzia problémy experimentálne model",
    de: "KI fragen Office Bauen Tag Review Issues experimentell Modell",
  },
  "settings.ai.master.group": { en: "Master switch", sk: "Hlavný vypínač", de: "Hauptschalter" },
  "settings.ai.master.hint": {
    en: "When this is on, no AI runs on the box: no model is pulled or started, and the pages hide their AI buttons.",
    sk: "Keď je toto zapnuté, na zariadení nebeží žiadna AI: nenaťahuje sa ani nespúšťa žiadny model a stránky skryjú tlačidlá AI.",
    de: "Wenn das an ist, läuft auf der Box keine KI: kein Modell wird geholt oder gestartet, und die Seiten verbergen ihre KI-Knöpfe.",
  },
  "settings.ai.master.title": { en: "Turn off all AI", sk: "Vypnúť všetku AI", de: "Alle KI ausschalten" },
  "settings.ai.master.detail": {
    en: "On by default. No language model is pulled or started, and every AI button is hidden.",
    sk: "Predvolene zapnuté. Nenaťahuje sa ani nespúšťa žiadny jazykový model a každé tlačidlo AI je skryté.",
    de: "Standardmäßig an. Es wird kein Sprachmodell geholt oder gestartet, und jeder KI-Knopf ist verborgen.",
  },
  "settings.ai.master.caption": {
    en: "Turn this off to let each feature follow its own switch below.",
    sk: "Vypnite toto, aby každá funkcia nasledovala svoj vlastný prepínač nižšie.",
    de: "Schalte das aus, damit jede Funktion ihrem eigenen Schalter unten folgt.",
  },
  "settings.ai.onDevice.group": { en: "On this device", sk: "Na tomto zariadení", de: "Auf diesem Gerät" },
  "settings.ai.onDevice.title": { en: "Where AI runs", sk: "Kde beží AI", de: "Wo KI läuft" },
  "settings.ai.onDevice.detail": {
    en: "Ask AI and the issue helpers run a small model (Gemma 3 270M) in this browser; Build with AI and Assistants always run on the box. Auto uses this device when it can and the box otherwise.",
    sk: "Ask AI a pomocníci k úlohám spúšťajú malý model (Gemma 3 270M) v tomto prehliadači; Build with AI a Assistenti vždy bežia na boxe. Auto použije toto zariadenie, keď môže, inak box.",
    de: "Ask AI und die Issue-Helfer führen ein kleines Modell (Gemma 3 270M) in diesem Browser aus; Build with AI und Assistenten laufen immer auf der Box. Auto nutzt dieses Gerät, wenn es kann, sonst die Box.",
  },
  "settings.ai.onDevice.auto": { en: "Auto (default)", sk: "Auto (predvolené)", de: "Auto (Standard)" },
  "settings.ai.onDevice.device": { en: "On this device", sk: "Na tomto zariadení", de: "Auf diesem Gerät" },
  "settings.ai.onDevice.box": { en: "On the box", sk: "Na boxe", de: "Auf der Box" },
  "settings.ai.onDevice.status": { en: "Model on this device", sk: "Model na tomto zariadení", de: "Modell auf diesem Gerät" },
  "settings.ai.onDevice.downloaded": { en: "Downloaded on this device", sk: "Stiahnuté na toto zariadenie", de: "Auf dieses Gerät heruntergeladen" },
  "settings.ai.onDevice.notDownloaded": { en: "Not downloaded on this device", sk: "Nestiahnuté na toto zariadenie", de: "Auf diesem Gerät nicht heruntergeladen" },
  "settings.ai.onDevice.backend": { en: "Uses {backend}", sk: "Používa {backend}", de: "Nutzt {backend}" },
  "settings.ai.onDevice.webgpu": { en: "WebGPU", sk: "WebGPU", de: "WebGPU" },
  "settings.ai.onDevice.wasm": { en: "WebAssembly", sk: "WebAssembly", de: "WebAssembly" },
  "settings.ai.onDevice.remove": { en: "Remove from this device", sk: "Odstrániť z tohto zariadenia", de: "Von diesem Gerät entfernen" },
  "settings.ai.onDevice.aiOff": { en: "AI is off.", sk: "AI je vypnutá.", de: "KI ist aus." },
  "settings.ai.needsMaster": {
    en: "Turn the master switch off first.",
    sk: "Najprv vypnite hlavný vypínač.",
    de: "Schalte zuerst den Hauptschalter aus.",
  },
  "settings.ai.office.group": { en: "Works today", sk: "Funguje dnes", de: "Funktioniert heute" },
  "settings.ai.office.title": { en: "Ask AI in LosOS Office", sk: "Spýtať sa AI v LosOS Office", de: "KI fragen in LosOS Office" },
  "settings.ai.office.detail": {
    en: "Selected text can be sent to the box's own model, whose answer can replace the selection. This is the AI feature that works on a new box.",
    sk: "Vybraný text sa dá poslať vlastnému modelu zariadenia, ktorého odpoveď môže nahradiť výber. Toto je funkcia AI, ktorá na novom zariadení funguje.",
    de: "Markierter Text kann an das eigene Modell der Box gehen, dessen Antwort die Markierung ersetzen kann. Das ist die KI-Funktion, die auf einer neuen Box funktioniert.",
  },
  "settings.ai.experimental.group": { en: "Experimental", sk: "Experimentálne", de: "Experimentell" },
  "settings.ai.experimental.hint": {
    en: "These features do not work properly yet. They stay off until you turn them on.",
    sk: "Tieto funkcie zatiaľ nefungujú spoľahlivo. Zostanú vypnuté, kým ich nezapnete.",
    de: "Diese Funktionen funktionieren noch nicht richtig. Sie bleiben aus, bis du sie einschaltest.",
  },
  "settings.ai.experimental.caption": {
    en: "Experimental: they stay off until you turn them on, and they may not work.",
    sk: "Experimentálne: zostanú vypnuté, kým ich nezapnete, a nemusia fungovať.",
    de: "Experimentell: sie bleiben aus, bis du sie einschaltest, und sie können scheitern.",
  },
  "settings.ai.assistant.title": { en: "Ask AI in the other apps", sk: "Spýtať sa AI v ostatných aplikáciách", de: "KI fragen in den anderen Apps" },
  "settings.ai.assistant.detail": {
    en: "Experimental. Ask AI about a file in LosOS Cloud, summarise mail, and the other apps' questions.",
    sk: "Experimentálne. Spýtať sa AI na súbor v LosOS Cloud, zhrnúť poštu a otázky ostatných aplikácií.",
    de: "Experimentell. Die KI zu einer Datei in LosOS Cloud fragen, Mail zusammenfassen und die Fragen der anderen Apps.",
  },
  "settings.ai.builder.title": { en: "Build with AI", sk: "Stavať s AI", de: "Mit KI bauen" },
  "settings.ai.builder.detail": {
    en: "Experimental. The Build with AI tabs of the widget editor and Your apps.",
    sk: "Experimentálne. Karty Stavať s AI v editore widgetov a Vo vašich aplikáciách.",
    de: "Experimentell. Die Mit-KI-bauen-Tabs des Widget-Editors und deiner Apps.",
  },
  "settings.ai.tag.title": { en: "LosOS Tag", sk: "LosOS Tag", de: "LosOS Tag" },
  "settings.ai.tag.detail": {
    en: "Experimental. The assistant people tag in chat (@LosOS), beside the custom assistants anyone on the box makes.",
    sk: "Experimentálne. Asistent, ktorého si v chate značíte (@LosOS), popri vlastných asistentoch.",
    de: "Experimentell. Der Assistent, den die Leute im Chat ansprechen (@LosOS), neben den eigenen Assistenten.",
  },
  "settings.ai.review.title": { en: "LosOS Reviewer", sk: "LosOS Reviewer", de: "LosOS Reviewer" },
  "settings.ai.review.detail": {
    en: "Experimental. The box's code model comments on pull requests in LosOS Repos. A repository still has to enable it in its own settings.",
    sk: "Experimentálne. Kódový model zariadenia komentuje pull requesty v LosOS Repos. Repozitár to ešte musí zapnúť vo vlastných nastaveniach.",
    de: "Experimentell. Das Code-Modell der Box kommentiert Pull Requests in LosOS Repos. Ein Repository muss es in seinen eigenen Einstellungen noch einschalten.",
  },
  "settings.ai.issues.title": { en: "Issue breakdown", sk: "Rozdelenie úloh", de: "Issue-Aufteilung" },
  "settings.ai.issues.detail": {
    en: "Experimental. Break down and summarise issues in LosOS Repos with the box's own model.",
    sk: "Experimentálne. Rozdeliť a zhrnúť úlohy v LosOS Repos vlastným modelom zariadenia.",
    de: "Experimentell. Issues in LosOS Repos mit dem eigenen Modell der Box aufteilen und zusammenfassen.",
  },
  "settings.ai.callsAgent.title": { en: "Voice agent in calls", sk: "Hlasový agent v hovoroch", de: "Sprachagent in Anrufen" },
  "settings.ai.callsAgent.detail": {
    en: "Experimental. Let a person add LosOS to a call as a voice agent in their browser.",
    sk: "Experimentálne. Umožní osobe pridať LosOS do hovoru ako hlasového agenta v prehliadači.",
    de: "Experimentell. Eine Person kann LosOS in einem Anruf als Sprachagenten in ihrem Browser hinzufügen.",
  },
  "settings.ai.faces.title": { en: "Face grouping in photos", sk: "Zoskupovanie tvárí na fotkách", de: "Gesichter in Fotos gruppieren" },
  "settings.ai.faces.detail": {
    en: "Experimental. Find faces in LosOS Cloud's photos and group them into people on this box.",
    sk: "Experimentálne. Nájsť tváre na fotkách v LosOS Cloud a zoskupiť ich do osôb na tomto zariadení.",
    de: "Experimentell. Gesichter in den Fotos von LosOS Cloud finden und auf dieser Box zu Personen gruppieren.",
  },
  "settings.ai.lend.note": {
    en: "Lending this box's memory to split models is on the Market pane.",
    sk: "Požičiavanie pamäte tohto zariadenia rozdeleným modelom je na paneli Trh.",
    de: "Das Verleihen des Speichers dieser Box an aufgeteilte Modelle liegt auf der Markt-Seite.",
  },
  "settings.panes.features.label": {
    en: "Features",
    sk: "Funkcie",
    de: "Funktionen",
  },
  "settings.panes.features.summary": {
    en: "Turn the box's features on and off: Cloud, Chat, Git, Mail, apps, the AI features and the rest, each with one switch.",
    sk: "Zapínajte a vypínajte funkcie zariadenia: Cloud, Chat, Git, Mail, aplikácie, funkcie AI a ďalšie, každú jedným prepínačom.",
    de: "Schalte die Funktionen der Box ein und aus: Cloud, Chat, Git, Mail, Apps, die KI-Funktionen und mehr, jede mit einem Schalter.",
  },
  "settings.panes.features.keywords": {
    en: "",
    sk: "funkcie zapnúť vypnúť zakázať služby chat pošta cloud aplikácie",
    de: "Funktionen deaktivieren aktivieren Dienste Chat Mail Cloud Apps",
  },
  "settings.panes.about.label": { en: "About", sk: "O zariadení", de: "Über" },
  "settings.panes.about.summary": {
    en: "What this box is, right now.",
    sk: "Čo je toto zariadenie práve teraz.",
    de: "Was diese Box gerade ist.",
  },
  "settings.panes.about.keywords": {
    en: "",
    sk: "verzia informácie identita kľúč správca aktualizácie",
    de: "Version Info Identität Schlüssel Admin Aktualisierungen",
  },
  "settings.panes.advanced.label": { en: "Advanced", sk: "Rozšírené", de: "Erweitert" },
  "settings.panes.advanced.summary": {
    en: "Every option this box declares, with a typed editor for each, including the ones the other panes do not show.",
    sk: "Každá možnosť, ktorú toto zariadenie deklaruje, s typovaným editorom pre každú, aj tie, ktoré ostatné panely nezobrazujú.",
    de: "Jede Option, die diese Box deklariert, mit einem passenden Editor, auch die, die die anderen Bereiche nicht zeigen.",
  },
  "settings.panes.advanced.keywords": {
    en: "",
    sk: "všetky možnosti voľby expert nix konfigurácia overrides",
    de: "alle Optionen Experte Nix Konfiguration Overrides",
  },
  "settings.panes.history.label": { en: "History", sk: "História", de: "Historie" },
  "settings.panes.history.summary": {
    en: "Every change to this box's configuration, committed and kept on LosOS Repos.",
    sk: "Každá zmena konfigurácie tohto zariadenia, uložená a uchovaná na LosOS Repos.",
    de: "Jede Änderung an der Konfiguration dieser Box, festgehalten und auf LosOS Repos aufbewahrt.",
  },
  "settings.panes.history.keywords": {
    en: "",
    sk: "git commit história záznam repozitár klonovať synchronizácia",
    de: "Git Commit Verlauf Protokoll Repository klonen Abgleich",
  },
  "settings.panes.logs.label": { en: "Logs", sk: "Záznamy", de: "Protokolle" },
  "settings.panes.logs.summary": {
    en: "What the box's services wrote down, with passwords and keys hidden.",
    sk: "Čo si služby zariadenia zapísali, so skrytými heslami a kľúčmi.",
    de: "Was die Dienste der Box aufgeschrieben haben, mit ausgeblendeten Passwörtern und Schlüsseln.",
  },
  "settings.panes.logs.keywords": {
    en: "",
    sk: "záznam záznamy denník chyba chyby upozornenie služba jadro zlyhanie hlásenie",
    de: "Protokoll Log Logs Journal Fehler Warnung Dienst Kernel Absturz Fehlerbericht",
  },
  "settings.panes.backup.label": { en: "Backup", sk: "Záloha", de: "Sicherung" },
  "settings.panes.backup.summary": {
    en: "Copies of your files and settings in a bucket you rent or on storage you bought on the mesh, encrypted before they leave the box.",
    sk: "Kópie vašich súborov a nastavení v úložisku, ktoré si prenajímate alebo ste kúpili v sieti, zašifrované ešte pred odoslaním zo zariadenia.",
    de: "Kopien deiner Dateien und Einstellungen in einem Bucket, den du mietest, oder auf Speicher, den du im Mesh gekauft hast, verschlüsselt, bevor sie die Box verlassen.",
  },
  "settings.panes.backup.keywords": {
    en: "",
    sk: "záloha zálohovať obnoviť obnova úložisko bucket s3 šifrovanie kópia kód obnovy",
    de: "Sicherung Backup sichern wiederherstellen Bucket S3 verschlüsseln Kopie Wiederherstellungscode",
  },
  "settings.panes.reset.label": { en: "Reset", sk: "Reset", de: "Zurücksetzen" },
  "settings.panes.reset.summary": {
    en: "Putting every setting back the way it came, or erasing the box altogether.",
    sk: "Vrátenie všetkých nastavení do pôvodného stavu alebo úplné vymazanie zariadenia.",
    de: "Alle Einstellungen so zurücksetzen, wie sie ab Werk waren, oder die Box ganz löschen.",
  },
  "settings.panes.reset.keywords": {
    en: "",
    sk: "výrobné predvolené vymazať začať odznova zmazať vrátiť obnoviť",
    de: "Werkseinstellungen Standard löschen neu anfangen rückgängig",
  },

  // ── Screen notices ────────────────────────────────────────────────────────
  "settings.notice.locked": {
    en: "Paste the admin key to change anything here. Nothing on this screen can be read or written without it.",
    sk: "Ak tu chcete niečo zmeniť, vložte správcovský kľúč. Bez neho sa na tejto obrazovke nedá nič prečítať ani zapísať.",
    de: "Füge den Admin-Schlüssel ein, um hier etwas zu ändern. Ohne ihn lässt sich auf dieser Seite nichts lesen oder schreiben.",
  },
  "settings.notice.loadError": {
    en: "This box's settings could not be read: {message}",
    sk: "Nastavenia tohto zariadenia sa nepodarilo načítať: {message}",
    de: "Die Einstellungen dieser Box konnten nicht gelesen werden: {message}",
  },

  // ── Apply bar ─────────────────────────────────────────────────────────────
  "settings.applyBar.spinner": { en: "Applying", sk: "Používa sa", de: "Wird angewendet" },
  "settings.applyBar.pending": {
    en: { one: "{count} change not applied yet", other: "{count} changes not applied yet" },
    sk: {
      one: "{count} zmena ešte nie je použitá",
      few: "{count} zmeny ešte nie sú použité",
      many: "{count} zmien ešte nie je použitých",
      other: "{count} zmien ešte nie je použitých",
    },
    de: {
      one: "{count} Änderung noch nicht angewendet",
      other: "{count} Änderungen noch nicht angewendet",
    },
  },
  "settings.applyBar.valid": {
    en: "This box rebuilds itself to take them on. It stays reachable while it works.",
    sk: "Zariadenie sa kvôli nim znovu zostaví. Počas toho zostane dostupné.",
    de: "Die Box baut sich neu, um sie zu übernehmen. Sie bleibt dabei erreichbar.",
  },
  "settings.applyBar.invalid": {
    en: "Fix what is marked before this can be applied.",
    sk: "Pred použitím opravte, čo je označené.",
    de: "Korrigiere zuerst, was markiert ist, dann lässt sich das anwenden.",
  },
  "settings.applyBar.discard": { en: "Discard", sk: "Zahodiť", de: "Verwerfen" },
  "settings.applyBar.apply": { en: "Apply", sk: "Použiť", de: "Anwenden" },

  // ── Form validation ───────────────────────────────────────────────────────
  "settings.form.hostEmpty": {
    en: "Give this box a name.",
    sk: "Pomenujte toto zariadenie.",
    de: "Gib dieser Box einen Namen.",
  },
  "settings.form.hostTooLong": {
    en: "A name is at most 63 characters.",
    sk: "Názov môže mať najviac 63 znakov.",
    de: "Ein Name hat höchstens 63 Zeichen.",
  },
  "settings.form.hostChars": {
    en: "Use letters, digits and hyphens only, starting and ending with a letter or a digit.",
    sk: "Použite iba písmená, číslice a pomlčky; na začiatku aj na konci musí byť písmeno alebo číslica.",
    de: "Nur Buchstaben, Ziffern und Bindestriche, am Anfang und Ende ein Buchstabe oder eine Ziffer.",
  },
  "settings.form.port": {
    en: "Pick a number between 1024 and 65535.",
    sk: "Zvoľte číslo od 1024 do 65535.",
    de: "Wähle eine Zahl zwischen 1024 und 65535.",
  },
  "settings.form.window": {
    en: "Set both ends of the window as a 24-hour time, HH:MM.",
    sk: "Zadajte oba konce okna ako 24-hodinový čas, HH:MM.",
    de: "Gib beide Enden des Zeitfensters als 24-Stunden-Zeit an, HH:MM.",
  },

  // ── Rebuild reports ───────────────────────────────────────────────────────
  "settings.form.applyingYours": {
    en: "Applying your changes",
    sk: "Vaše zmeny sa používajú",
    de: "Deine Änderungen werden angewendet",
  },
  "settings.form.buildingMessage": {
    en: "This box is rebuilding itself. It stays reachable while it works.",
    sk: "Zariadenie sa znovu zostavuje. Počas toho zostane dostupné.",
    de: "Die Box baut sich gerade neu. Sie bleibt dabei erreichbar.",
  },
  "settings.form.doneTitle": {
    en: "Changes applied",
    sk: "Zmeny sú použité",
    de: "Änderungen angewendet",
  },
  "settings.form.doneMessage": {
    en: "This box is running the new settings.",
    sk: "Zariadenie beží s novými nastaveniami.",
    de: "Die Box läuft mit den neuen Einstellungen.",
  },
  "settings.form.failedTitle": {
    en: "The changes could not be applied",
    sk: "Zmeny sa nepodarilo použiť",
    de: "Die Änderungen konnten nicht angewendet werden",
  },
  "settings.form.failedMessage": {
    en: "Nothing changed. This box is still running its previous settings.",
    sk: "Nič sa nezmenilo. Zariadenie stále beží s predchádzajúcimi nastaveniami.",
    de: "Nichts hat sich geändert. Die Box läuft weiter mit ihren bisherigen Einstellungen.",
  },
  "settings.form.joinedTitle": {
    en: "Applying changes",
    sk: "Zmeny sa používajú",
    de: "Änderungen werden angewendet",
  },
  "settings.form.joinedMessage": {
    en: "This box is already rebuilding itself.",
    sk: "Zariadenie sa už znovu zostavuje.",
    de: "Die Box baut sich bereits neu.",
  },
  "settings.form.resetTitle": {
    en: "Putting everything back",
    sk: "Všetko sa vracia do pôvodného stavu",
    de: "Alles wird zurückgesetzt",
  },
  "settings.form.starting": { en: "Starting…", sk: "Spúšťa sa…", de: "Wird gestartet…" },
  "settings.form.didNotStart": {
    en: "That did not start",
    sk: "Nepodarilo sa to spustiť",
    de: "Das ließ sich nicht starten",
  },
  "settings.form.noAnswer": {
    en: "This box did not answer.",
    sk: "Zariadenie neodpovedalo.",
    de: "Die Box hat nicht geantwortet.",
  },

  // ── Catalogue search ──────────────────────────────────────────────────────
  "settings.catalogue.noAnswer": {
    en: "The search did not come back.",
    sk: "Vyhľadávanie neodpovedalo.",
    de: "Die Suche hat nicht geantwortet.",
  },

  // ── Formatters ────────────────────────────────────────────────────────────
  "settings.format.noTime": { en: "no time", sk: "žiadny čas", de: "keine Zeit" },
  "settings.format.minutesShort": { en: "{count} min", sk: "{count} min", de: "{count} Min." },
  "settings.format.hoursMinutes": {
    en: "{hours} h {minutes} min",
    sk: "{hours} h {minutes} min",
    de: "{hours} Std. {minutes} Min.",
  },
  "settings.format.hours": {
    en: { one: "{count} hour", other: "{count} hours" },
    sk: {
      one: "{count} hodina",
      few: "{count} hodiny",
      many: "{count} hodín",
      other: "{count} hodín",
    },
    de: { one: "{count} Stunde", other: "{count} Stunden" },
  },
  "settings.format.minutes": {
    en: { one: "{count} minute", other: "{count} minutes" },
    sk: {
      one: "{count} minúta",
      few: "{count} minúty",
      many: "{count} minút",
      other: "{count} minút",
    },
    de: { one: "{count} Minute", other: "{count} Minuten" },
  },

  // ── Compute window ────────────────────────────────────────────────────────
  "settings.window.notSet": {
    en: "The hours are not set.",
    sk: "Hodiny nie sú nastavené.",
    de: "Die Stunden sind nicht festgelegt.",
  },
  "settings.window.nothing": {
    en: "Nothing is shared. The window starts and ends at the same minute.",
    sk: "Nič sa nezdieľa. Okno sa začína aj končí v tú istú minútu.",
    de: "Nichts wird geteilt. Das Zeitfenster beginnt und endet in derselben Minute.",
  },
  "settings.window.shared": {
    en: "Shared from {start} until {end}. That is {length} a day, your local time.",
    sk: "Zdieľa sa od {start} do {end}. To je {length} denne, podľa vášho miestneho času.",
    de: "Geteilt von {start} bis {end}. Das ergibt {length} am Tag, in deiner Ortszeit.",
  },
  "settings.window.sharedWraps": {
    en: "Shared from {start} until {end}, across midnight. That is {length} a day, your local time.",
    sk: "Zdieľa sa od {start} do {end}, cez polnoc. To je {length} denne, podľa vášho miestneho času.",
    de: "Geteilt von {start} bis {end}, über Mitternacht. Das ergibt {length} am Tag, in deiner Ortszeit.",
  },

  // ── Capacity meter ────────────────────────────────────────────────────────
  "settings.capacity.label": {
    en: "{used} in use by this box, {lent} holding copies for the mesh, {free} free of {total}.",
    sk: "{used} používa toto zariadenie, {lent} zaberajú kópie pre sieť mesh, {free} voľných z {total}.",
    de: "{used} nutzt diese Box, {lent} belegen Kopien für das Mesh, {free} von {total} frei.",
  },
  "settings.capacity.yours": { en: "Yours", sk: "Vaše", de: "Deins" },
  "settings.capacity.lent": {
    en: "Lent to the mesh",
    sk: "Požičané sieti mesh",
    de: "An das Mesh verliehen",
  },
  "settings.capacity.free": { en: "Free", sk: "Voľné", de: "Frei" },
  "settings.capacity.total": { en: "{total} in total", sk: "spolu {total}", de: "{total} insgesamt" },
  "settings.capacity.unmeasured": {
    en: "This box has not reported how full its disk is.",
    sk: "Zariadenie nenahlásilo, aký plný je jeho disk.",
    de: "Die Box hat nicht gemeldet, wie voll ihre Festplatte ist.",
  },
  "settings.capacity.loading": {
    en: "Asking this box how full its disk is…",
    sk: "Zisťuje sa, aký plný je disk zariadenia…",
    de: "Die Box wird gefragt, wie voll ihre Festplatte ist…",
  },
  "settings.capacity.error": {
    en: "This box did not answer when asked how full its disk is.",
    sk: "Zariadenie neodpovedalo na otázku, aký plný je jeho disk.",
    de: "Die Box hat auf die Frage, wie voll ihre Festplatte ist, nicht geantwortet.",
  },
  "settings.capacity.absent": {
    en: "This box cannot yet report how full its disk is, so there is nothing to draw here.",
    sk: "Zariadenie zatiaľ nevie nahlásiť, aký plný je jeho disk, takže tu nie je čo zobraziť.",
    de: "Die Box kann noch nicht melden, wie voll ihre Festplatte ist, deshalb gibt es hier nichts anzuzeigen.",
  },
  "settings.capacity.noSize": {
    en: "This box answered without a size for its disk.",
    sk: "Zariadenie odpovedalo, ale bez veľkosti disku.",
    de: "Die Box hat geantwortet, aber ohne die Größe ihrer Festplatte.",
  },
});
