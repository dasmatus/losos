/* What a rule reads out of a password. Each function does what its Rust
 * twin in backend/documents-core/src/password_rules/ does; the cases both are tested on are
 * in backend/password-rules.json. */

/** How many times any of the words stands in the text, whatever its case. */
export function wordsFound(text: string, words: readonly string[]): number {
  const lower = text.toLowerCase();
  return words.reduce((sum, word) => sum + lower.split(word.toLowerCase()).length - 1, 0);
}

export function digitSum(text: string): number {
  return [...text].reduce((sum, letter) => sum + (/[0-9]/.test(letter) ? Number(letter) : 0), 0);
}

const months = (
  "january february march april may june july august september october november december " +
  "január február marec apríl máj jún júl september október " +
  "januar februar märz mai juni juli oktober dezember"
).split(" ");

export function namesAMonth(text: string): boolean {
  return wordsFound(text, months) > 0;
}

const romanWorth: Record<string, number> = { I: 1, V: 5, X: 10, L: 50, C: 100, D: 500, M: 1000 };

export function romanNumerals(text: string): string[] {
  return text.match(/[IVXLCDM]+/g) ?? [];
}

/** A letter before a larger one counts against it, as in IX. */
function readRoman(numeral: string): number {
  let total = 0;
  let largest = 0;
  for (const letter of [...numeral].reverse()) {
    const worth = romanWorth[letter] ?? 0;
    if (worth < largest) total = Math.max(0, total - worth);
    else {
      total += worth;
      largest = worth;
    }
  }
  return total;
}

/** Every numeral multiplied together, or null with none to multiply. */
export function romanProduct(text: string): number | null {
  const numerals = romanNumerals(text);
  return numerals.length === 0 ? null : numerals.reduce((product, numeral) => product * readRoman(numeral), 1);
}

const elements = (
  "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr " +
  "Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu " +
  "Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am Cm Bk Cf Es Fm Md No Lr " +
  "Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og"
).split(" ");

/** The elements, left to right; a two-letter symbol wins over a one-letter one. */
export function elementsIn(text: string): string[] {
  const found: string[] = [];
  for (let at = 0; at < text.length; ) {
    const symbol = [text.slice(at, at + 2), text.slice(at, at + 1)].find((part) => elements.includes(part));
    if (symbol !== undefined) found.push(symbol);
    at += symbol?.length ?? 1;
  }
  return found;
}

export function elementSum(text: string): number {
  return elementsIn(text).reduce((sum, symbol) => sum + elements.indexOf(symbol) + 1, 0);
}

/** Any four digits in a row, from the year 1000 on. */
export function hasLeapYear(text: string): boolean {
  return [...text.matchAll(/(?=([0-9]{4}))/g)].some((match) => {
    const year = Number(match[1]);
    return year >= 1000 && year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  });
}

const moons = ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"];

/** The moon at a moment, from a new moon in January 2000 and 29.53 days. */
export function moonAt(now: number): string {
  const month = 2_551_443;
  const age = Math.max(0, now - 947_182_440) % month;
  return moons[Math.ceil(Math.floor((age * 16) / month) / 2) % 8] ?? "🌑";
}

/** The moon of today, or of a day either way. */
export function showsTheMoon(text: string, now: number): boolean {
  const day = 86_400;
  return [now - day, now, now + day].some((moment) => text.includes(moonAt(moment)));
}

export function isPrime(count: number): boolean {
  if (count < 2) return false;
  for (let by = 2; by * by <= count; by++) if (count % by === 0) return false;
  return true;
}
