/* Finding IBANs in a text (lib/sensitive.ts): a country's two letters, two
 * check digits, then as many letters and digits as that country's IBANs
 * have, single spaces between them allowed. The next one is looked for
 * right where the last one ended, so two in a row are both found. */

/** How long an IBAN is, by country, from the SWIFT registry. */
enum IbanLength {
  AD = 24, AE = 23, AL = 28, AT = 20, AZ = 28, BA = 20, BE = 16, BG = 22, BH = 22, BR = 29, BY = 28, CH = 21, CR = 22,
  CY = 28, CZ = 24, DE = 22, DK = 18, DO = 28, EE = 20, EG = 29, ES = 24, FI = 18, FO = 18, FR = 27, GB = 22, GE = 22,
  GI = 23, GL = 18, GR = 27, GT = 28, HR = 21, HU = 28, IE = 22, IL = 23, IQ = 23, IS = 26, IT = 27, JO = 30, KW = 30,
  KZ = 20, LB = 28, LC = 32, LI = 21, LT = 20, LU = 20, LV = 21, MC = 27, MD = 24, ME = 22, MK = 19, MR = 27, MT = 31,
  MU = 30, NL = 18, NO = 15, PK = 24, PL = 28, PS = 29, PT = 25, QA = 29, RO = 24, RS = 22, SA = 24, SC = 31, SE = 24,
  SI = 19, SK = 24, SM = 27, ST = 25, SV = 28, TL = 23, TN = 24, TR = 26, UA = 29, VA = 22, VG = 24, XK = 20,
}

export interface FoundIban {
  iban: string;
  start: number;
  end: number;
}

/** ISO 7064 mod 97-10, as an IBAN is checked. */
export function ibanValid(iban: string): boolean {
  const moved = iban.slice(4) + iban.slice(0, 4);
  let rest = 0;
  for (const ch of moved) {
    const value = ch >= "A" ? ch.charCodeAt(0) - 55 : ch.charCodeAt(0) - 48;
    rest = value > 9 ? (rest * 100 + value) % 97 : (rest * 10 + value) % 97;
  }
  return rest === 1;
}

/** The IBAN that begins at `start`, if a valid one does. */
function ibanAt(text: string, start: number): FoundIban | null {
  const country = text.slice(start, start + 2).toUpperCase();
  const length: number | undefined = IbanLength[country as keyof typeof IbanLength];
  if (length === undefined) return null;
  let iban = "";
  let at = start;
  while (iban.length < length) {
    if (iban.length >= 4 && text[at] === " ") at += 1;
    const ch = text[at] ?? "";
    if (!/^[A-Za-z0-9]$/.test(ch)) return null;
    iban += ch.toUpperCase();
    at += 1;
  }
  return ibanValid(iban) ? { iban, start, end: at } : null;
}

/** Every IBAN in `text`, in order. */
export function ibansIn(text: string): FoundIban[] {
  const found: FoundIban[] = [];
  const begins = /[A-Za-z]{2}\d{2}/g;
  for (let match = begins.exec(text); match !== null; match = begins.exec(text)) {
    const start = match.index;
    // Inside a longer word it is no IBAN, unless that word is one before it.
    const before = text.slice(Math.max(0, start - 2), start);
    const own = start === found.at(-1)?.end || !/[\p{L}\p{N}]$/u.test(before);
    const iban = own ? ibanAt(text, start) : null;
    if (iban !== null) found.push(iban);
    begins.lastIndex = iban?.end ?? start + 1;
  }
  return found;
}
