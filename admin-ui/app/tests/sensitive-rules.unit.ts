/* The rules detector's positives for every category in EN, DE and SK.
 * Negatives, details and the combined detector: sensitive-detector.unit.ts.
 *   bun tests/sensitive-rules.unit.ts */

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

console.log('sensitive-rules: ok');
