/* The rules detector's negatives, details and precedence, and
 * combinedDetector keeping to the rules when the model is not allowed.
 *   bun tests/sensitive-detector.unit.ts */

import assert from './assert.ts';
import { combinedDetector, reasonKey, type Category, type Detector } from '../src/chat/sensitive/detector.ts';
import { CATEGORIES, ruleMatch } from '../src/chat/sensitive/rules.ts';

const CATEGORY_LIST = CATEGORIES;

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

console.log('sensitive-detector: ok');
