import { defineMessages } from "./define";

/* The notice for a person outside Slovakia and the EEA
 * (sensitive/jurisdiction.ts): which law applies is not known there, so the
 * title and reasons name the duty, never a statute. */

export default defineMessages({
  "superDuperSecureMessaging.lawTitleElsewhere": {
    en: "This is usually kept confidential by law",
    sk: "Toto zákon zvyčajne vyžaduje držať v dôvernosti",
    de: "Das muss nach dem Gesetz meist vertraulich bleiben",
  },
  "superDuperSecureMessaging.reasonElsewhere.health": {
    en: "Medical information is confidential under privacy and medical secrecy laws in most countries.",
    sk: "Zdravotné informácie sú vo väčšine krajín dôverné podľa zákonov o ochrane súkromia a lekárskom tajomstve.",
    de: "Medizinische Informationen sind in den meisten Ländern durch Datenschutz und ärztliche Schweigepflicht vertraulich.",
  },
  "superDuperSecureMessaging.reasonElsewhere.beliefs": {
    en: "Sexual orientation, religion, political views, ethnic origin and genetic data are sensitive data that most privacy laws protect.",
    sk: "Sexuálna orientácia, náboženstvo, politické názory, etnický pôvod a genetické údaje sú citlivé údaje, ktoré chráni väčšina zákonov o súkromí.",
    de: "Sexuelle Orientierung, Religion, politische Meinung, ethnische Herkunft und genetische Daten sind sensible Daten, die die meisten Datenschutzgesetze schützen.",
  },
  "superDuperSecureMessaging.reasonElsewhere.criminal": {
    en: "Criminal records are sensitive data that most privacy laws protect.",
    sk: "Záznamy v registri trestov sú citlivé údaje, ktoré chráni väčšina zákonov o súkromí.",
    de: "Vorstrafen sind sensible Daten, die die meisten Datenschutzgesetze schützen.",
  },
  "superDuperSecureMessaging.reasonElsewhere.identity": {
    en: "ID numbers open the door to identity theft, and most privacy laws protect them.",
    sk: "Čísla dokladov otvárajú cestu ku krádeži identity a chráni ich väčšina zákonov o súkromí.",
    de: "Ausweisnummern öffnen dem Identitätsdiebstahl die Tür, und die meisten Datenschutzgesetze schützen sie.",
  },
  "superDuperSecureMessaging.reasonElsewhere.banking": {
    en: "Card and account details are protected by banking secrecy and privacy laws in most countries.",
    sk: "Údaje o karte a účte chráni vo väčšine krajín bankové tajomstvo a zákony o súkromí.",
    de: "Karten- und Kontodaten schützen in den meisten Ländern das Bankgeheimnis und der Datenschutz.",
  },
  "superDuperSecureMessaging.reasonElsewhere.tax": {
    en: "Tax matters are confidential under tax secrecy laws in most countries.",
    sk: "Daňové záležitosti sú vo väčšine krajín dôverné podľa zákonov o daňovom tajomstve.",
    de: "Steuersachen sind in den meisten Ländern durch das Steuergeheimnis vertraulich.",
  },
  "superDuperSecureMessaging.reasonElsewhere.secrecy": {
    en: "This is covered by a duty of secrecy: a lawyer's or doctor's professional secrecy, a trade secret or an NDA.",
    sk: "Vzťahuje sa na to povinnosť mlčanlivosti: profesijné tajomstvo advokáta či lekára, obchodné tajomstvo alebo NDA.",
    de: "Hier gilt eine Schweigepflicht: das Berufsgeheimnis von Anwalt oder Arzt, ein Geschäftsgeheimnis oder eine NDA.",
  },
  "superDuperSecureMessaging.reasonElsewhere.insider": {
    en: "Unpublished news that moves a share price is inside information, and passing it on is illegal in most markets.",
    sk: "Nezverejnená správa, ktorá hýbe cenou akcií, je dôverná informácia a jej šírenie je na väčšine trhov nezákonné.",
    de: "Unveröffentlichte Nachrichten, die einen Aktienkurs bewegen, sind Insiderinformationen, und ihre Weitergabe ist an den meisten Märkten verboten.",
  },
  "superDuperSecureMessaging.reasonElsewhere.credentials": {
    en: "Passwords and access codes must stay secret, and privacy laws in most countries require them kept secure.",
    sk: "Heslá a prístupové kódy musia zostať tajné a zákony o súkromí vo väčšine krajín vyžadujú ich ochranu.",
    de: "Passwörter und Zugangscodes müssen geheim bleiben, und die Datenschutzgesetze der meisten Länder verlangen ihren Schutz.",
  },
});
