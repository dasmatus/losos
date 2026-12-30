import { defineMessages } from "./define";

/* The people an edge gateway keeps for its boxes (src/manage/people/). What
 * it shares with a box's own Users pane is in users.ts and moderation.ts. */

export default defineMessages({
  "gatewayPeople.title": { en: "People", sk: "Ľudia", de: "Personen" },
  "gatewayPeople.summary": {
    en: "Who may sign in to the boxes, what each person can change there, and the rules for signing in. Every box takes them, also one that is off now or joins later.",
    sk: "Kto sa môže prihlásiť do zariadení, čo tam môže meniť a aké pravidlá platia pre prihlásenie. Prevezme to každé zariadenie, aj to, ktoré je teraz vypnuté alebo sa pripojí neskôr.",
    de: "Wer sich an den Boxen anmelden darf, was jede Person dort ändern kann und welche Regeln für die Anmeldung gelten. Jede Box übernimmt das, auch eine, die gerade aus ist oder später beitritt.",
  },
  "gatewayPeople.strip": {
    en: "{name} keeps the people of this box and its sign-in rules",
    sk: "Ľudí tohto zariadenia a pravidlá prihlásenia spravuje {name}",
    de: "{name} verwaltet die Personen dieser Box und ihre Anmelderegeln",
  },
  "gatewayPeople.list": { en: "On every box", sk: "Na všetkých zariadeniach", de: "Auf jeder Box" },
  "gatewayPeople.none": { en: "Nobody yet", sk: "Zatiaľ nikto", de: "Noch niemand" },
  "gatewayPeople.noneHint": {
    en: "Add someone below, or put an account that one box has on every box.",
    sk: "Pridajte niekoho nižšie alebo dajte účet jedného zariadenia na všetky.",
    de: "Füge unten jemanden hinzu, oder übernimm ein Konto einer Box auf alle Boxen.",
  },
  "gatewayPeople.caption": {
    en: "A person can change their own password on any box, and it then works on all of them. Each person sets up their authenticator app and passkeys on each box. The person who claimed a box keeps their account there as it is.",
    sk: "Každý si môže zmeniť vlastné heslo na ktoromkoľvek zariadení a potom platí na všetkých. Overovaciu aplikáciu a prístupové kľúče si každý nastaví na každom zariadení. Kto si zariadenie prevzal, tomu tam účet zostane tak, ako je.",
    de: "Jede Person kann ihr Passwort an jeder Box ändern, danach gilt es an allen. Authenticator-App und Passkeys richtet sie an jeder Box ein. Wer eine Box übernommen hat, behält das Konto dort, wie es ist.",
  },
  "gatewayPeople.owns": { en: "Claimed {list}", sk: "Prevzaté zariadenia: {list}", de: "Hat übernommen: {list}" },
  "gatewayPeople.suspend": { en: "Suspend", sk: "Pozastaviť", de: "Sperren" },
  "gatewayPeople.resume": { en: "End suspension", sk: "Zrušiť pozastavenie", de: "Sperre aufheben" },
  "gatewayPeople.suspendTitle": { en: "Suspend {name}?", sk: "Pozastaviť účet {name}?", de: "{name} sperren?" },
  "gatewayPeople.suspendBody": {
    en: "They cannot sign in to any box until you end the suspension.",
    sk: "Kým pozastavenie nezrušíte, neprihlási sa do žiadneho zariadenia.",
    de: "Bis du die Sperre aufhebst, ist keine Anmeldung an einer Box möglich.",
  },
  "gatewayPeople.suspended": { en: "Suspended {name} on every box", sk: "Účet {name} je pozastavený na všetkých zariadeniach", de: "{name} ist an allen Boxen gesperrt" },
  "gatewayPeople.resumed": { en: "{name} can sign in again", sk: "{name} sa môže znova prihlásiť", de: "{name} kann sich wieder anmelden" },
  "gatewayPeople.removeBody": {
    en: "They can no longer sign in to any box, except one they claimed. Their files on each box stay where they are.",
    sk: "Do žiadneho zariadenia sa už neprihlási, okrem toho, ktoré si prevzal alebo prevzala. Súbory na každom zariadení zostanú, kde sú.",
    de: "Eine Anmeldung ist an keiner Box mehr möglich, außer an einer selbst übernommenen. Die Dateien auf jeder Box bleiben, wo sie sind.",
  },
  "gatewayPeople.added": { en: "Added {name} to every box", sk: "Účet {name} je pridaný na všetky zariadenia", de: "{name} zu allen Boxen hinzugefügt" },
  "gatewayPeople.failed": { en: "The people did not change", sk: "Ľudia sa nezmenili", de: "Die Personen wurden nicht geändert" },
  "gatewayPeople.elsewhere": { en: "On one box only", sk: "Iba na jednom zariadení", de: "Nur auf einer Box" },
  "gatewayPeople.elsewhereHint": {
    en: "These accounts were made on a box before it joined. They stay there and work there.",
    sk: "Tieto účty vznikli na zariadení pred jeho pripojením. Zostávajú na ňom a fungujú na ňom.",
    de: "Diese Konten wurden auf einer Box angelegt, bevor sie beitrat. Sie bleiben dort und funktionieren dort.",
  },
  "gatewayPeople.onBox": { en: "{name} on {box}", sk: "{name} na {box}", de: "{name} auf {box}" },
  "gatewayPeople.ownerOf": { en: "{name}, who claimed {box}", sk: "{name}, prevzaté zariadenie {box}", de: "{name}, hat {box} übernommen" },
  "gatewayPeople.adopt": { en: "Put on every box", sk: "Dať na všetky zariadenia", de: "Auf jede Box übernehmen" },
  "gatewayPeople.adoptTitle": { en: "Put {name} on every box?", sk: "Dať účet {name} na všetky zariadenia?", de: "{name} auf jede Box übernehmen?" },
  "gatewayPeople.adoptBody": {
    en: "They sign in to every box with the password they have now. An account called {name} on another box becomes this one and takes this password.",
    sk: "Do každého zariadenia sa prihlási svojím terajším heslom. Účet {name} na inom zariadení sa stane týmto účtom a prevezme toto heslo.",
    de: "Die Anmeldung an jeder Box geschieht mit dem jetzigen Passwort. Ein Konto namens {name} auf einer anderen Box wird zu diesem und übernimmt dieses Passwort.",
  },
  "gatewayPeople.formCaption": {
    en: "They sign in to every box with this name and password. LosOS Cloud and LosOS Repos open under their own name, with files of their own on each box.",
    sk: "Do každého zariadenia sa prihlásia týmto menom a heslom. LosOS Cloud a LosOS Repos sa im otvoria pod ich vlastným menom, s vlastnými súbormi na každom zariadení.",
    de: "Sie melden sich an jeder Box mit diesem Namen und Passwort an. LosOS Cloud und LosOS Repos öffnen sich unter ihrem eigenen Namen, auf jeder Box mit eigenen Dateien.",
  },
  "gatewayPeople.undecided": {
    en: "Not set here yet, so each box keeps its own rules. Save to use these on every box.",
    sk: "Tu ešte nenastavené, preto má každé zariadenie vlastné pravidlá. Uložením začnú tieto platiť na všetkých.",
    de: "Hier noch nicht festgelegt, daher behält jede Box ihre eigenen Regeln. Speichere, damit diese an allen Boxen gelten.",
  },
  "gatewayPeople.box.waiting": { en: "{name} is taking the people.", sk: "{name} preberá ľudí.", de: "{name} übernimmt die Personen." },
  "gatewayPeople.box.offline": {
    en: "{name} is offline and takes the people when it is back.",
    sk: "{name} je nedostupné a ľudí prevezme po návrate.",
    de: "{name} ist nicht erreichbar und übernimmt die Personen, sobald die Box zurück ist.",
  },
  "gatewayPeople.box.failed": { en: "{name} did not take the people: {message}", sk: "{name} neprevzalo ľudí: {message}", de: "{name} hat die Personen nicht übernommen: {message}" },
});
