/* Rules detector (src/chat/sensitive/rules.ts): positives for EVERY
 * category in EN, DE and SK; legal covers NDA, trade secret, merger/insider,
 * lawyer, criminal record, divorce/custody/adoption, union, sexual
 * orientation, religion, political opinions, ethnic origin, genetic and
 * biometric data, banking secrecy; negatives in all three languages; IBAN
 * and birth number; combinedDetector falls back to rules when the model is
 * not allowed and then never touches the model.
 *
 *   bun tests/sensitive-rules.unit.ts
 */

import assert from './assert.ts';
import { combinedDetector, reasonKey, type Category, type Detector } from '../src/chat/sensitive/detector.ts';
import { CATEGORIES, ruleMatch } from '../src/chat/sensitive/rules.ts';

const CATEGORY_LIST: Category[] = ["tax", "finance", "personal", "employment", "health", "credentials", "legal"];
assert.deepEqual([...CATEGORIES].sort(), [...CATEGORY_LIST].sort(), 'all seven categories');

/* Positives: at least two per language per category. */
const POSITIVES: Record<Category, { en: string[]; de: string[]; sk: string[] }> = {
  tax: {
    en: ["I need to file my tax return.", "The tax office asked for my VAT number."],
    de: ["Ich muss meine Steuererklärung abgeben.", "Das Finanzamt hat meine Steuernummer angefragt."],
    sk: ["Musím podať daňové priznanie.", "Daňový úrad žiada moju sadzbu dph."],
  },
  finance: {
    en: ["My salary went up this month.", "Here is my payslip for October."],
    de: ["Mein Gehalt ist gestiegen.", "Hier ist mein Lohnzettel."],
    sk: ["Moja výplata je vyššia.", "Tu je moja výplatná páska."],
  },
  personal: {
    en: ["My date of birth is in May.", "Here is my passport."],
    de: ["Mein Geburtsdatum ist im Mai.", "Hier ist mein Personalausweis."],
    sk: ["Môj dátum narodenia je v máji.", "Tu je môj občiansky preukaz."],
  },
  employment: {
    en: ["I signed my employment contract.", "My notice period ends in March."],
    de: ["Ich habe meinen Arbeitsvertrag unterschrieben.", "Meine Kündigungsfrist endet im März."],
    sk: ["Tu je pracovná zmluva.", "Moja vypovedná doba končí v marci."],
  },
  health: {
    en: ["The doctor explained my diagnosis.", "My blood test results came back."],
    de: ["Der Arzt hat meine Diagnose erklärt.", "Meine Blutwerte sind da."],
    sk: ["Lekár mi vysvetlil diagnózu.", "Príšli výsledky krvných testov."],
  },
  credentials: {
    en: ["The wifi password is hunter2.", "My PIN is 4411."],
    de: ["Das Passwort lautet hunter2.", "Meine PIN ist 4411."],
    sk: ["Heslo k wifi je kocka123.", "Môj PIN je 4411."],
  },
  legal: {
    en: [
      "This is covered by an NDA.",
      "Our trade secret must not leak.",
      "The merger is not public; insider trading rules apply.",
      "Insider information from the acquisition must stay private.",
      "My lawyer told me not to speak.",
      "My attorney advised me.",
      "He has a criminal record.",
      "The police investigation has my name.",
      "We are getting a divorce.",
      "Fighting over custody of the children.",
      "The adoption paperwork is sealed.",
      "I am a member of a trade union.",
      "My sexual orientation is private.",
      "My religion is Catholic.",
      "These are my political opinions.",
      "My ethnic origin is recorded.",
      "My genetic data was tested.",
      "Biometric data, including my fingerprint.",
      "Banking secrecy forbids disclosure.",
    ],
    de: [
      "Das fällt unter eine Geheimhaltungsvereinbarung.",
      "Das ist ein Betriebsgeheimnis.",
      "Die Übernahme ist noch nicht öffentlich.",
      "Insiderhandel ist verboten; Insiderinformationen sind vertraulich.",
      "Mein Anwalt sagt, ich soll schweigen.",
      "Meine Rechtsanwältin berät mich.",
      "Er ist vorbestraft; sein Führungszeugnis ist schlecht.",
      "Die Polizei ermittelt; Strafverfahren laufen.",
      "Wir lassen uns scheiden; die Scheidung ist beschlossen.",
      "Sorgerecht für die Kinder wird verhandelt.",
      "Die Adoption ist noch nicht öffentlich.",
      "Ich bin in einer Gewerkschaft.",
      "Meine sexuelle Orientierung ist privat.",
      "Meine Religion ist katholisch.",
      "Das sind meine politische Meinung.",
      "Meine ethnische Herkunft wurde erfasst.",
      "Genetische Daten wurden untersucht.",
      "Biometrische Daten wie Fingerabdruck.",
      "Bankgeheimnis verbietet Auskunft.",
    ],
    sk: [
      "Toto je pod NDA.",
      "Na toto sa vzťahuje dohoda o mlčanlivosti.",
      "Toto je obchodné tajomstvo.",
      "Akvizícia ešte nie je verejná.",
      "Insider informácie sú tajné.",
      "Môj advokát mi radil.",
      "Právnik pomôže.",
      "Má výťažok z registra trestov.",
      "Trestné stíhanie ešte beží.",
      "Rozvod je v plnej náklade.",
      "Riešime opatrovníctvo detí.",
      "Adopcia je potvrdená.",
      "Som v odboroch; odborové príslušníctvo je tajné.",
      "Moja sexuálna orientácia je súkromná.",
      "Moje náboženstvo je katolícke.",
      "Toto sú moje politické názory.",
      "Etnický pôvod sa zaznamenáva.",
      "Genetické údaje boli testované.",
      "Biometrické údaje ako odtlačok prsta.",
      "Bankové tajomstvo zakazuje výpis.",
    ],
  },
};

for (const category of CATEGORY_LIST) {
  for (const lang of ["en", "de", "sk"] as const) {
    const samples = POSITIVES[category][lang];
    assert.ok(samples.length >= 2, `${category}/${lang}: at least 2 positives`);
    for (const text of samples) {
      assert.equal(ruleMatch(text), category, `${category}/${lang}: ${text}`);
    }
  }
}

/* Legal subtopics, per language (already inside POSITIVES.legal; checked
 * again here by phrase so nothing legally confidential is missed). */
const LEGAL_TOPICS: Record<string, [string, string, string]> = {
  nda: ["This is covered by an NDA.", "Geheimhaltungsvereinbarung", "Dohoda o mlčanlivosti"],
  tradeSecret: ["trade secret", "Betriebsgeheimnis", "obchodné tajomstvo"],
  mergerInsider: ["merger and insider trading", "Übernahme und Insiderhandel", "fúzia a insider informácie"],
  lawyer: ["my lawyer", "mein Anwalt", "môj advokát"],
  criminalRecord: ["criminal record", "Führungszeugnis", "register trestov"],
  divorceCustodyAdoption: ["divorce custody adoption", "Scheidung Sorgerecht Adoption", "rozvod opatrovníctvo adopcia"],
  union: ["union membership", "Gewerkschaft", "odborové príslušníctvo"],
  sexualOrientation: ["sexual orientation", "sexuelle Orientierung", "sexuálna orientácia"],
  religion: ["religion", "Religion", "náboženstvo"],
  politicalOpinions: ["political opinions", "politische Meinung", "politické názory"],
  ethnicOrigin: ["ethnic origin", "ethnische Herkunft", "etnický pôvod"],
  geneticBiometric: ["genetic data biometric data", "genetische Daten biometrische Daten", "genetické údaje biometrické údaje"],
  bankingSecrecy: ["banking secrecy", "Bankgeheimnis", "bankové tajomstvo"],
};
for (const [topic, samples] of Object.entries(LEGAL_TOPICS)) {
  for (const text of samples) {
    assert.equal(ruleMatch(text), "legal", `legal topic ${topic}: ${text}`);
  }
}

/* Diacritics and case. */
assert.equal(ruleMatch("DAS IST EIN BETRIEBSGEHEIMNIS"), "legal");
assert.equal(ruleMatch("môj RODNÉ ČÍSLO"), "personal");
assert.equal(ruleMatch("Matusova DIAGNÓZA"), "health");
assert.equal(ruleMatch("DaňOVÉ Priznanie"), "tax");

/* Negatives: at least six per language. */
const NEGATIVES: Record<"en" | "de" | "sk", string[]> = {
  en: [
    "Want to grab lunch tomorrow?",
    "Did you see the football match last night?",
    "It's raining again here, what a dreary weather.",
    "Shopping list: bread, milk, eggs, cheese.",
    "The meeting is at 3 pm on Tuesday.",
    "Happy birthday!",
    "The slides are ready for review.",
  ],
  de: [
    "Gehen wir morgen Mittagessen?",
    "Hast du das Fußballspiel gesehen?",
    "Es regnet heute, schlechtes Wetter.",
    "Einkaufsliste: Brot, Milch, Eier, Käse.",
    "Das Treffen ist um 15 Uhr.",
    "Schönen Geburtstag!",
    "Die Folien sind fertig.",
  ],
  sk: [
    "Ideme zajtra na obed?",
    "Videl si včera ten futbal?",
    "Dnes prší, zlé počasie.",
    "Nákupný zoznam: chlieb, mlieko, vajcia, syr.",
    "Stretnutie je o 15:00.",
    "Všetko najlepšie k narodeninám!",
    "Prezentácia je hotová.",
  ],
};
for (const [lang, samples] of Object.entries(NEGATIVES)) {
  assert.ok(samples.length >= 6, `${lang}: at least 6 negatives`);
  for (const text of samples) assert.equal(ruleMatch(text), null, `${lang} negative: ${text}`);
}

/* A word inside another word does not match. */
assert.equal(ruleMatch("The passwords are safe"), "credentials"); // keyword passwords
assert.equal(ruleMatch("passwordless screens"), null); // `password` inside `passwordless` does not match
assert.equal(ruleMatch("This taxidermy exhibit"), null); // `tax` inside `taxidermy`
assert.equal(ruleMatch("A diagnosisx report"), null);

/* Structured details from src/lib/sensitive.ts. */
assert.equal(ruleMatch("Send it to GB82WEST12345698765432 please."), "finance", 'IBAN (mod-97)');
assert.equal(ruleMatch("IBAN: SK31 1200 0000 1987 4263 7541 thanks"), "finance", 'IBAN spaced');
assert.equal(ruleMatch("narodený 900101/0018"), "personal", 'birth number');
assert.equal(ruleMatch("rodné číslo 9001010018"), "personal", 'birth number without slash');
assert.equal(ruleMatch("my card is 4242 4242 4242 4242"), "finance", 'card (Luhn + network)');

/* Precedence when several match. */
assert.equal(ruleMatch("password details for my bank account tax return lawyer"), "credentials");
assert.equal(ruleMatch("my lawyer and my health records and my salary"), "legal");
assert.equal(ruleMatch("my diagnosis and my address"), "health");
assert.equal(ruleMatch("my address and my salary"), "personal");
assert.equal(ruleMatch("my salary and my employment contract"), "finance"); // finance before employment
assert.equal(ruleMatch("my employment contract and my tax return"), "employment"); // employment before tax

/* reasonKey */
assert.equal(reasonKey("tax"), "superDuperSecureMessaging.reason.tax");
for (const category of CATEGORY_LIST) assert.equal(reasonKey(category), `superDuperSecureMessaging.reason.${category}`);

/* combinedDetector: modelAllowed() false -> rules only; model never touched. */
const exploding: Detector = {
  detect(): Promise<Category | null> {
    throw new Error("the model must not be touched");
  },
};
const rulesOnly = combinedDetector({ modelAllowed: () => false, model: exploding });
assert.equal(await rulesOnly.detect("I need to file my tax return."), "tax");
assert.equal(await rulesOnly.detect("What a lovely day."), null);
assert.equal(await rulesOnly.detect("My password is hunter2."), "credentials");
// ...including when the rules would find nothing but the model would.
assert.equal(await rulesOnly.detect(""), null);

/* When allowed, a model answer other than none wins; none falls back to rules. */
const saysLegal = combinedDetector({ modelAllowed: () => true, model: { detect: () => Promise.resolve("legal") } });
assert.equal(await saysLegal.detect("hello"), "legal");
const saysNone = combinedDetector({ modelAllowed: () => true, model: { detect: () => Promise.resolve(null) } });
assert.equal(await saysNone.detect("I need to file my tax return."), "tax");
const modelBroken = combinedDetector({ modelAllowed: () => true, model: { detect: () => Promise.reject(new Error("no")) } });
assert.equal(await modelBroken.detect("I need to file my tax return."), "tax");

console.log('sensitive-rules: ok');
