import { defineMessages } from "./define";

/* The card above a chat's input bar when a message touches something the law
 * requires kept confidential (src/chat/secure/popup.tsx), for a person in
 * Slovakia: a title, then the ground and the law behind it. The EEA's and
 * everyone else's wording is in secure-chat-law-{eea,elsewhere}.ts. */

export default defineMessages({
  "superDuperSecureMessaging.lawTitle": {
    en: "The law requires this to stay confidential",
    sk: "Zákon vyžaduje, aby to zostalo dôverné",
    de: "Das Gesetz verlangt, dass das vertraulich bleibt",
  },
  "superDuperSecureMessaging.reason.health": {
    en: "Health data is a special category under GDPR Art. 9, and medical records are confidential under Slovak Act No. 576/2004 Coll.",
    sk: "Zdravotné údaje sú osobitnou kategóriou podľa čl. 9 GDPR a zdravotná dokumentácia je dôverná podľa zákona č. 576/2004 Z. z.",
    de: "Gesundheitsdaten sind eine besondere Kategorie nach Art. 9 DSGVO, und Krankenakten sind nach dem slowakischen Gesetz Nr. 576/2004 vertraulich.",
  },
  "superDuperSecureMessaging.reason.beliefs": {
    en: "Sexual orientation, religion, political views, union membership, ethnic origin and genetic data are special categories under GDPR Art. 9.",
    sk: "Sexuálna orientácia, náboženstvo, politické názory, členstvo v odboroch, etnický pôvod a genetické údaje sú osobitné kategórie podľa čl. 9 GDPR.",
    de: "Sexuelle Orientierung, Religion, politische Meinung, Gewerkschaftszugehörigkeit, ethnische Herkunft und genetische Daten sind besondere Kategorien nach Art. 9 DSGVO.",
  },
  "superDuperSecureMessaging.reason.criminal": {
    en: "Criminal convictions and offences are protected under GDPR Art. 10 and Slovak Act No. 330/2007 Coll. on the criminal register.",
    sk: "Odsúdenia a trestné činy chráni čl. 10 GDPR a zákon č. 330/2007 Z. z. o registri trestov.",
    de: "Strafrechtliche Verurteilungen und Straftaten schützen Art. 10 DSGVO und das slowakische Gesetz Nr. 330/2007 über das Strafregister.",
  },
  "superDuperSecureMessaging.reason.identity": {
    en: "ID numbers are protected personal data: national identifiers under GDPR Art. 87, the Slovak birth number under § 78 of Act No. 18/2018 Coll.",
    sk: "Čísla dokladov sú chránené osobné údaje: národné identifikátory podľa čl. 87 GDPR a rodné číslo podľa § 78 zákona č. 18/2018 Z. z.",
    de: "Ausweisnummern sind geschützte personenbezogene Daten: nationale Kennziffern nach Art. 87 DSGVO, die slowakische Geburtsnummer nach § 78 des Gesetzes Nr. 18/2018.",
  },
  "superDuperSecureMessaging.reason.banking": {
    en: "Card and account details are protected by GDPR and by banking secrecy under § 91 of Slovak Act No. 483/2001 Coll.",
    sk: "Údaje o karte a účte chráni GDPR a bankové tajomstvo podľa § 91 zákona č. 483/2001 Z. z.",
    de: "Karten- und Kontodaten schützen die DSGVO und das Bankgeheimnis nach § 91 des slowakischen Gesetzes Nr. 483/2001.",
  },
  "superDuperSecureMessaging.reason.tax": {
    en: "Tax matters are covered by tax secrecy under § 11 of Slovak Act No. 563/2009 Coll.",
    sk: "Daňové záležitosti spadajú pod daňové tajomstvo podľa § 11 zákona č. 563/2009 Z. z.",
    de: "Steuersachen fallen unter das Steuergeheimnis nach § 11 des slowakischen Gesetzes Nr. 563/2009.",
  },
  "superDuperSecureMessaging.reason.secrecy": {
    en: "This is covered by a duty of secrecy: an attorney's (§ 23 of Act No. 586/2003 Coll.), a trade secret (§ 17 of the Commercial Code, EU Directive 2016/943) or an NDA.",
    sk: "Vzťahuje sa na to povinnosť mlčanlivosti: advokátska (§ 23 zákona č. 586/2003 Z. z.), obchodné tajomstvo (§ 17 Obchodného zákonníka, smernica EÚ 2016/943) alebo NDA.",
    de: "Hier gilt eine Schweigepflicht: die anwaltliche (§ 23 des Gesetzes Nr. 586/2003), ein Geschäftsgeheimnis (§ 17 Handelsgesetzbuch, EU-Richtlinie 2016/943) oder eine NDA.",
  },
  "superDuperSecureMessaging.reason.insider": {
    en: "Unpublished news that moves a share price is inside information, and EU Market Abuse Regulation No. 596/2014 forbids passing it on.",
    sk: "Nezverejnená správa, ktorá hýbe cenou akcií, je dôverná informácia a nariadenie EÚ o zneužívaní trhu č. 596/2014 zakazuje ju šíriť.",
    de: "Unveröffentlichte Nachrichten, die einen Aktienkurs bewegen, sind Insiderinformationen, und die EU-Marktmissbrauchsverordnung Nr. 596/2014 verbietet ihre Weitergabe.",
  },
  "superDuperSecureMessaging.reason.credentials": {
    en: "Passwords and access codes must be kept secure under GDPR Art. 32 and the Slovak Cybersecurity Act No. 69/2018 Coll.",
    sk: "Heslá a prístupové kódy treba chrániť podľa čl. 32 GDPR a zákona o kybernetickej bezpečnosti č. 69/2018 Z. z.",
    de: "Passwörter und Zugangscodes müssen nach Art. 32 DSGVO und dem slowakischen Cybersicherheitsgesetz Nr. 69/2018 geschützt werden.",
  },
});
