/* The rules' negatives, identifiers and precedence, and combinedDetector:
 * strong signals first, the model only when allowed.
 *   bun tests/sensitive-detector.unit.ts */

import assert from './assert.ts';
import { combinedDetector, type Category, type Detector } from '../src/chat/sensitive/detector.ts';
import { ruleMatch } from '../src/chat/sensitive/rules.ts';

/* Diacritics and case. */
assert.equal(ruleMatch("DAS IST EIN BETRIEBSGEHEIMNIS"), "secrecy");
assert.equal(ruleMatch("môj RODNÉ ČÍSLO"), "identity");
assert.equal(ruleMatch("MOJA DIAGNÓZA je zlá"), "health");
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
    "I'm going to the doctor and then to the bank.",
    "The lawyer series on TV is great.",
  ],
  de: [
    "Gehen wir morgen Mittagessen?",
    "Hast du das Fußballspiel gesehen?",
    "Es regnet heute, schlechtes Wetter.",
    "Einkaufsliste: Brot, Milch, Eier, Käse.",
    "Das Treffen ist um 15 Uhr.",
    "Schönen Geburtstag!",
    "Die Folien sind fertig.",
    "Ich gehe zum Arzt und danach zur Bank.",
  ],
  sk: [
    "Ideme zajtra na obed?",
    "Videl si včera ten futbal?",
    "Dnes prší, zlé počasie.",
    "Nákupný zoznam: chlieb, mlieko, vajcia, syr.",
    "Stretnutie je o 15:00.",
    "Všetko najlepšie k narodeninám!",
    "Prezentácia je hotová.",
    "Idem k lekárovi a potom do banky.",
  ],
};
for (const [lang, samples] of Object.entries(NEGATIVES)) {
  assert.ok(samples.length >= 6, `${lang}: at least 6 negatives`);
  for (const text of samples) assert.equal(ruleMatch(text), null, `${lang} negative: ${text}`);
}

/* Talk about a password gives none away. */
for (const text of ["My password is not working.", "The password is wrong.", "The API key is missing.", "Heslo je zlé.", "Heslo bolo zmenené.", "Das Passwort ist abgelaufen."]) {
  assert.equal(ruleMatch(text), null, text);
}
for (const text of ["the password is wrongway7", "login: root / toor", "heslo na wifi je modrymedved", "prihlásenie: matus / Kocur123", "Das Passwort ist Erdbeere"]) {
  assert.equal(ruleMatch(text), "credentials", text);
}

/* A word inside another word does not match. */
assert.equal(ruleMatch("Our passwords are rotated monthly."), null); // no value given
assert.equal(ruleMatch("taxidermy return audit"), null);

/* Identifiers from src/lib/sensitive.ts, proven by check digits. */
assert.equal(ruleMatch("Send it to GB82WEST12345698765432 please."), "banking", 'IBAN (mod-97)');
assert.equal(ruleMatch("IBAN: SK31 1200 0000 1987 4263 7541 thanks"), "banking", 'IBAN spaced');
assert.equal(ruleMatch("narodený 900101/0018"), "identity", 'birth number');
assert.equal(ruleMatch("my card is 4242 4242 4242 4242"), "banking", 'card (Luhn + network)');

/* Precedence when several match. */
assert.equal(ruleMatch("my password is x1 and my rodné číslo"), "credentials");
assert.equal(ruleMatch("my passport number and my bank statement"), "identity");
assert.equal(ruleMatch("my bank statement and my medical records"), "banking");
assert.equal(ruleMatch("my medical records and my criminal record"), "health");
assert.equal(ruleMatch("an NDA about the tax audit"), "secrecy");


/* combinedDetector: modelAllowed() false -> rules only; model never touched. */
const exploding: Detector = {
  detect(): Promise<Category | null> {
    throw new Error("the model must not be touched");
  },
};
const rulesOnly = combinedDetector({ modelAllowed: () => false, model: exploding });
assert.equal(await rulesOnly.detect("I need to file my tax return."), "tax");
assert.equal(await rulesOnly.detect("I'm worried about my health."), null);
assert.equal(await rulesOnly.detect("What a lovely day."), null);
assert.equal(await rulesOnly.detect("My password is hunter2."), "credentials");
// ...including when the rules would find nothing but the model would.
assert.equal(await rulesOnly.detect(""), null);

/* When allowed: a strong signal decides without the model, else the model. */
const saysHealth = combinedDetector({ modelAllowed: () => true, model: { detect: () => Promise.resolve("health") } });
assert.equal(await saysHealth.detect("hello over there"), "health");
// A picked name, a link or a word or two are no prose: the model is not asked.
for (const text of ["hello", "@tag-losos-tag:minty-losos.local ", "@tag-losos-tag:minty-losos.local yo", "https://example.org/a b"]) {
  assert.equal(await saysHealth.detect(text), null, text);
}
assert.equal(await saysHealth.detect("My PIN is 4411."), "credentials");
const saysNone = combinedDetector({ modelAllowed: () => true, model: { detect: () => Promise.resolve(null) } });
assert.equal(await saysNone.detect("I need to file my tax return."), "tax");
assert.equal(await saysNone.detect("hello over there"), null);
const modelBroken = combinedDetector({ modelAllowed: () => true, model: { detect: () => Promise.reject(new Error("no")) } });
assert.equal(await modelBroken.detect("hello over there"), null);

console.log('sensitive-detector: ok');
