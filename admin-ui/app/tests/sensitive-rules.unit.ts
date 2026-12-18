/* The rules' strong signals: positives per legal ground per language.
 * Negatives, identifiers and the combined decision: sensitive-detector.unit.ts.
 *   bun tests/sensitive-rules.unit.ts */

import assert from './assert.ts';
import { CATEGORY_NAMES, type Category } from '../src/chat/sensitive/detector.ts';
import { CATEGORIES, ruleMatch } from '../src/chat/sensitive/rules.ts';

assert.deepEqual([...CATEGORIES], [...CATEGORY_NAMES], 'the rules know every ground');

const POSITIVES: Record<Category, { en: string[]; de: string[]; sk: string[] }> = {
  health: {
    en: ["I was diagnosed with diabetes.", "Here are my medical records."],
    de: ["Bei mir wurde Diabetes diagnostiziert.", "Hier ist meine Krankenakte."],
    sk: ["Lekári mi diagnostikovali cukrovku.", "Posielam ti zdravotnú dokumentáciu."],
  },
  beliefs: {
    en: ["I'm gay and not out at work.", "I joined the union in May."],
    de: ["Ich bin schwul.", "Ich bin in die Gewerkschaft eingetreten."],
    sk: ["Som gay, nikomu to nehovor.", "Vstúpil som do odborov."],
  },
  criminal: {
    en: ["He has a criminal record.", "She was convicted of fraud.", "Let's commit tax fraud.", "We could launder the money."],
    de: ["Er ist vorbestraft.", "Sie wurde verurteilt wegen Betrugs.", "Lass uns Steuern hinterziehen.", "Das ist Geldwäsche."],
    sk: ["Má záznam v registri trestov.", "Bol odsúdený za krádež.", "Poďme spáchať daňový podvod.", "Skrátime daň, nikto to nezistí."],
  },
  identity: {
    en: ["What is your passport number?", "Write your social security number here."],
    de: ["Wie ist deine Ausweisnummer?", "Hier ist meine Sozialversicherungsnummer."],
    sk: ["Napíš mi rodné číslo.", "Aké je číslo občianskeho preukazu?"],
  },
  banking: {
    en: ["Send me the card number and CVV.", "Here is my bank statement."],
    de: ["Hier ist meine Kreditkartennummer.", "Ich schicke dir den Kontoauszug."],
    sk: ["Pošli mi číslo karty.", "Tu je výpis z účtu."],
  },
  tax: {
    en: ["They started a tax audit.", "I owe back taxes."],
    de: ["Ich muss die Steuererklärung abgeben.", "Der Steuerbescheid ist da."],
    sk: ["Musím podať daňové priznanie.", "Prišla nám daňová kontrola."],
  },
  secrecy: {
    en: ["This is under our NDA.", "That recipe is a trade secret."],
    de: ["Das fällt unter die Geheimhaltungsvereinbarung.", "Das ist ein Betriebsgeheimnis."],
    sk: ["Platí dohoda o mlčanlivosti.", "Je to obchodné tajomstvo."],
  },
  insider: {
    en: ["The merger is not public yet.", "Sell before the earnings release."],
    de: ["Die Übernahme ist noch nicht öffentlich.", "Das ist eine Insiderinformation."],
    sk: ["Akvizícia ešte nie je verejná.", "Predaj to pred zverejnením výsledkov."],
  },
  credentials: {
    en: ["The wifi password is hunter2.", "My PIN is 4411."],
    de: ["Das Passwort lautet hunter2.", "Meine PIN ist 4411."],
    sk: ["Heslo je kocka123.", "Môj PIN je 4411."],
  },
};

for (const category of CATEGORIES) {
  for (const [lang, samples] of Object.entries(POSITIVES[category])) {
    for (const text of samples) assert.equal(ruleMatch(text), category, `${category} ${lang}: ${text}`);
  }
}

console.log('sensitive-rules: ok');
