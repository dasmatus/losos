import { defineMessages } from "./define";

/* The notice's reasons for a person elsewhere in the EEA
 * (sensitive/jurisdiction.ts): EU law only, no Slovak act. Beliefs and
 * insider dealing reuse secure-chat-law.ts, which cites EU law alone. */

export default defineMessages({
  "superDuperSecureMessaging.reasonEea.health": {
    en: "Health data is a special category under GDPR Art. 9, and medical secrecy keeps patient records confidential in every EEA country.",
    sk: "Zdravotné údaje sú osobitnou kategóriou podľa čl. 9 GDPR a lekárske tajomstvo chráni zdravotnú dokumentáciu v každej krajine EHP.",
    de: "Gesundheitsdaten sind eine besondere Kategorie nach Art. 9 DSGVO, und die ärztliche Schweigepflicht schützt Krankenakten in jedem EWR-Land.",
  },
  "superDuperSecureMessaging.reasonEea.criminal": {
    en: "Criminal convictions and offences may be processed only under official authority, under GDPR Art. 10.",
    sk: "Odsúdenia a trestné činy možno spracúvať len pod dohľadom orgánu verejnej moci podľa čl. 10 GDPR.",
    de: "Strafrechtliche Verurteilungen und Straftaten dürfen nach Art. 10 DSGVO nur unter behördlicher Aufsicht verarbeitet werden.",
  },
  "superDuperSecureMessaging.reasonEea.identity": {
    en: "National ID numbers are protected personal data, and GDPR Art. 87 lets each country guard them more strictly.",
    sk: "Národné identifikačné čísla sú chránené osobné údaje a čl. 87 GDPR umožňuje každej krajine chrániť ich prísnejšie.",
    de: "Nationale Kennziffern sind geschützte personenbezogene Daten, und Art. 87 DSGVO erlaubt jedem Land, sie strenger zu schützen.",
  },
  "superDuperSecureMessaging.reasonEea.banking": {
    en: "Card and account details are protected personal data under GDPR, and national banking secrecy keeps them confidential.",
    sk: "Údaje o karte a účte sú chránené osobné údaje podľa GDPR a národné bankové tajomstvo ich drží v dôvernosti.",
    de: "Karten- und Kontodaten sind nach der DSGVO geschützte personenbezogene Daten, und das nationale Bankgeheimnis hält sie vertraulich.",
  },
  "superDuperSecureMessaging.reasonEea.tax": {
    en: "Tax matters are covered by tax secrecy in national law, and tax data is protected personal data under GDPR.",
    sk: "Daňové záležitosti spadajú pod daňové tajomstvo podľa národného práva a daňové údaje sú chránené osobné údaje podľa GDPR.",
    de: "Steuersachen fallen unter das Steuergeheimnis des nationalen Rechts, und Steuerdaten sind nach der DSGVO geschützte personenbezogene Daten.",
  },
  "superDuperSecureMessaging.reasonEea.secrecy": {
    en: "This is covered by a duty of secrecy: professional secrecy such as a lawyer's, a trade secret under EU Directive 2016/943, or an NDA.",
    sk: "Vzťahuje sa na to povinnosť mlčanlivosti: profesijná, napríklad advokátska, obchodné tajomstvo podľa smernice EÚ 2016/943 alebo NDA.",
    de: "Hier gilt eine Schweigepflicht: eine berufliche wie die anwaltliche, ein Geschäftsgeheimnis nach der EU-Richtlinie 2016/943 oder eine NDA.",
  },
  "superDuperSecureMessaging.reasonEea.credentials": {
    en: "Passwords and access codes must be kept secure under GDPR Art. 32.",
    sk: "Heslá a prístupové kódy treba chrániť podľa čl. 32 GDPR.",
    de: "Passwörter und Zugangscodes müssen nach Art. 32 DSGVO geschützt werden.",
  },
});
