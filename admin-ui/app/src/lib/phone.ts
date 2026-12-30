/* How a phone number is written, everywhere one is shown: "+421 905 123 456",
 * whatever spaces, dashes or 0 in front it was saved with. Without a country
 * code, the contact's name decides whether it is Slovak (name-origin.ts). What
 * is saved stays as it was typed; a number like 112 keeps its digits. */

import { Jurisdiction, LawOf } from "@/chat/sensitive/jurisdiction";
import { getLocale } from "@/lib/i18n";
import { NameOrigin } from "@/lib/name-origin";

enum Prefix {
  Slovakia = "421",
  Czechia = "420",
}

export class PhoneNumber {
  readonly #typed: string;
  /** Only its digits, with a + in front of a country code. */
  readonly #digits: string;

  /** `slovak`: whether a number without a country code is a Slovak one. */
  constructor(typed: string, slovak: boolean) {
    this.#typed = typed.trim();
    const digits = this.#typed.replace(/^(\+|00)([\d ]+)\(0\)/, "$1$2").replace(PhoneNumber.#gaps(), "").replace(/^00/, "+");
    // Nine digits after the 0, which a mobile number is often saved without.
    const local = slovak ? /^(?:0([2-589]\d{8})|(9\d{8}))$/.exec(digits) : null;
    this.#digits = local === null ? digits : `+${Prefix.Slovakia}${local[1] ?? local[2]}`;
  }

  /** The number of the contact called `name`. */
  static of(name: string, typed: string): PhoneNumber {
    return new PhoneNumber(typed, NameOrigin.slovak(name, PhoneNumber.inSlovakia()));
  }

  /** Whether the person reading is in Slovakia, by language or time zone. */
  static inSlovakia(): boolean {
    return getLocale() === "sk" || LawOf.here() === Jurisdiction.Slovakia;
  }

  static #gaps(): RegExp {
    return /[\s().\-/\u2010-\u2015]+/g;
  }

  /** A mobile, 800 or Czech number in threes, a Slovak landline by its area. */
  static #grouped(digits: string): string | null {
    const found = /^\+(421|420)(\d{9})$/.exec(digits);
    if (found === null) return null;
    const [, country = "", rest = ""] = found;
    const parts =
      country === Prefix.Slovakia && rest.startsWith("2")
        ? /^(\d)(\d{4})(\d{4})$/
        : country === Prefix.Slovakia && /^[345]/.test(rest)
          ? /^(\d\d)(\d{3})(\d{4})$/
          : /^(\d{3})(\d{3})(\d{3})$/;
    return `+${country} ${rest.replace(parts, "$1 $2 $3")}`;
  }

  /** The number as a person reads it. */
  text(): string {
    if (!/^\+?\d+$/.test(this.#digits)) return this.#typed;
    return PhoneNumber.#grouped(this.#digits) ?? this.#typed.replace(/^00/, "+").replace(PhoneNumber.#gaps(), " ").trim();
  }

  /** The address that dials it. */
  href(): string {
    return `tel:${this.#digits.replace(/[^\d+*#]/g, "")}`;
  }

  /** Whether typing `words` in a search finds it, in any way of writing it. */
  matches(words: string): boolean {
    const asked = words.replace(PhoneNumber.#gaps(), "").replace(/^00/, "+");
    if (!/^\+?\d{2,}$/.test(asked)) return false;
    const home = this.#digits.startsWith(`+${Prefix.Slovakia}`) ? `0${this.#digits.slice(4)}` : "";
    return this.#digits.includes(asked) || home.includes(asked);
  }
}
