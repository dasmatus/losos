import {
  digitSum,
  elementsIn,
  elementSum,
  hasLeapYear,
  isPrime,
  namesAMonth,
  romanNumerals,
  romanProduct,
  showsTheMoon,
  wordsFound,
} from "./readings";
import type { CharacterClass, Check, Setting } from "./types";

const classes: Record<CharacterClass, RegExp> = {
  lower: /\p{Lowercase}/u,
  upper: /\p{Uppercase}/u,
  digit: /\p{N}/u,
  symbol: /[^\p{Alphabetic}\p{N}\s]/u,
};

/** Whether the password keeps the rule; null when only the box can tell. */
export function keeps(check: Check, password: string, { name, now }: Setting): boolean | null {
  const letters = [...password];
  switch (check.kind) {
    case "length":
      return letters.length >= check.min;
    case "count":
      return letters.filter((letter) => classes[check.of].test(letter)).length >= check.min;
    case "contains":
      return wordsFound(password, check.any) >= check.times;
    case "avoids":
      return wordsFound(password, check.any) === 0;
    case "avoidsName":
      return name === "" || wordsFound(password, [name]) === 0;
    case "digitSum":
      return digitSum(password) === check.total;
    case "month":
      return namesAMonth(password);
    case "roman":
      return romanNumerals(password).length > 0;
    case "romanProduct":
      return romanProduct(password) === check.total;
    case "element":
      return elementsIn(password).some((symbol) => symbol.length === 2);
    case "elementSum":
      return elementSum(password) === check.total;
    case "leapYear":
      return hasLeapYear(password);
    case "moonPhase":
      return showsTheMoon(password, now);
    case "ownLength":
      return password.includes(String(letters.length));
    case "primeLength":
      return isPrime(letters.length);
    // A pattern is lososd's to read: a browser gives `\d` another meaning,
    // and one like `(a+)+$` would hang the page.
    case "pattern":
    default:
      return null;
  }
}
