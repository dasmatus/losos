/* Extra regexes per category and language (rules.ts). Matching runs on
 * normalized, lowercased, diacritic-stripped text and adds word boundaries,
 * so sources must be diacritic-free. */

import type { Category } from "./detector";

export const PATTERNS: Record<Category, Record<"en" | "de" | "sk", string[]>> = {
  tax: {
    en: [
      "vat\\s*(?:number|id|no|code|registration)",
      "tax\\s+(?:return|refund|audit|office|authority|payment|bill|assessment)",
      "income\\s+tax|corporate\\s+tax|sales\\s+tax|value\\s+added\\s+tax",
    ],
    de: [
      "(?:umsatzsteuer|mehrwertsteuer|steuer)(?:nummer|identifikationsnummer|id|konto)",
      "finanzamt", "steuererklarung", "steuernachzahlung|steuerrueckerstattung",
    ],
    sk: [
      "danove\\s+priznanie", "danovy\\s+urad", "(?:cislo|kod|registracia)\\s+dph",
      "dph\\s*(?:cislo|kod)", "dan\\s+z\\s+prijmu",
    ],
  },
  finance: {
    en: [
      "iban", "bank\\s+account(?:\\s+number|\\s+details)?", "card\\s+(?:number|details|ending)",
      "payslip", "bank\\s+statement",
    ],
    de: [
      "iban", "kontonummer", "kontoauszug", "lohnzettel", "kreditkartennummer",
    ],
    sk: [
      "iban", "cislo\\s+uctu", "vypis\\s+z\\s+uctu", "vyplatna\\s+paska", "cislo\\s+karty",
    ],
  },
  personal: {
    en: [
      "date\\s+of\\s+birth", "passport\\s+number", "id\\s+card\\s+number",
      "social\\s+security\\s+number", "home\\s+address",
    ],
    de: [
      "geburtsdatum", "ausweisnummer", "personalausweis", "sozialversicherungsnummer",
      "wohnadresse",
    ],
    sk: [
      "datum\\s+narodenia", "cislo\\s+obcianskeho\\s+preukazu", "obciansky\\s+preukaz",
      "rodne\\s+cislo", "trvale\\s+bydlisko",
    ],
  },
  employment: {
    en: [
      "notice\\s+period", "performance\\s+review", "disciplinary\\s+(?:action|hearing|meeting)",
      "termination\\s+(?:letter|notice)", "employment\\s+contract",
    ],
    de: [
      "kundigung(?:sfrist|sschreiben)?", "leistungsbewertung", "disziplinarverfahren", "abmahnung",
      "arbeitsvertrag",
    ],
    sk: [
      "vypovedna\\s+doba", "vypoved", "hodnotenie\\s+zamestnanca", "karne\\s+opatrenie",
      "pracovna\\s+zmluva",
    ],
  },
  health: {
    en: [
      "diagnosed\\s+with", "diagnosis\\s+(?:of|:)", "blood\\s+test", "test\\s+results",
      "medical\\s+record",
    ],
    de: [
      "diagnostiziert\\s+mit", "diagnose\\s*:", "bluttest", "krankenakte", "verschrieben",
    ],
    sk: [
      "diagnostikovany", "diagnostikovane", "diagnoza\\s*:", "krvny\\s+test", "lekarska\\s+sprava",
    ],
  },
  credentials: {
    en: [
      "password\\s*(?:is|was|:|=)\\s*\\S+", "pin\\s*(?:is|was|:|=)\\s*\\d+",
      "api[ -]?key\\s*(?:is|was|:|=)\\s*\\S+",
      "(?:access|secret|private|auth(?:entication)?|bearer)\\s+(?:token|key|code)\\s*(?:is|was|:|=)\\s*\\S+",
    ],
    de: [
      "passwort\\s*(?:lautet|ist|war|:|=)\\s*\\S+", "pin\\s*(?:lautet|ist|war|:|=)\\s*\\d+",
      "api[ -]?(?:key|schlussel)\\s*(?:lautet|ist|war|:|=)\\s*\\S+",
      "zugangsdaten\\s*(?:lauten|sind|:|=)",
    ],
    sk: [
      "heslo\\s*(?:je|bol|bolo|:|=)\\s*\\S+", "pin\\s*(?:je|bol|:|=)\\s*\\d+",
      "api[ -]?kluc\\s*(?:je|bol|:|=)\\s*\\S+", "prihlasovacie\\s+udaje\\s*(?:su|:|=)",
    ],
  },
  legal: {
    en: [
      "non[- ]disclosure(?:\\s+agreement)?", "privileged\\s+communication", "criminal\\s+record",
      "family\\s+court", "signed\\s+(?:an\\s+)?nda",
    ],
    de: [
      "geheimhaltungsvereinbarung", "vertraulichkeitsvereinbarung", "fuehrungszeugnis",
      "fuhrungszeugnis", "familiengericht", "mandantengeheimnis",
    ],
    sk: [
      "dohoda\\s+o\\s+mlcanlivosti", "register\\s+trestov", "rodinny\\s+sud",
      "obchodne\\s+tajomstvo",
    ],
  },
};
