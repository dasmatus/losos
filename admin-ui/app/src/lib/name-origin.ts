/* Whether a contact's name reads as Slovak, for a phone number saved without
 * its country code. A naive Bayes classifier over the letters of the names in
 * name-examples.json; it runs in this browser and keeps and sends nothing. */

import examples from "./name-examples.json";

enum Label {
  Slovak = "slovak",
  Elsewhere = "elsewhere",
}

enum Tuning {
  /** Letters in the longest piece of a name that is counted. */
  Piece = 4,
  /** Added to every count, so an unseen piece decides nothing alone. */
  Smoothing = 0.5,
  /** The head start of the Slovak side for a reader in Slovakia, where most
   *  people somebody knows have Slovak numbers whatever they are called. */
  Home = 2.2,
  /** The lead a Slovak name needs for a reader anywhere else. */
  Away = 1,
}

class Counts {
  readonly #seen = new Map<string, number>();
  readonly #words: Set<string>;
  #total = 0;

  constructor(names: readonly string[]) {
    // Each word also without its accents: many people type names that way.
    const words = names.flatMap((row) => row.split(" ")).flatMap((word) => [...new Set([word, NameOrigin.plain(word)])]);
    this.#words = new Set(words.map((word) => word.toLowerCase()));
    for (const piece of words.flatMap((word) => NameOrigin.pieces(word))) {
      this.#seen.set(piece, (this.#seen.get(piece) ?? 0) + 1);
      this.#total += 1;
    }
  }

  /** Whether the word is one of the examples, with or without accents. */
  has(word: string): boolean {
    return this.#words.has(NameOrigin.plain(word).toLowerCase());
  }

  /** The logarithm of how often names of this kind have the piece. */
  weight(piece: string): number {
    return Math.log(((this.#seen.get(piece) ?? 0) + Tuning.Smoothing) / (this.#total + Tuning.Smoothing));
  }
}

export class NameOrigin {
  static #learned: Record<Label, Counts> | null = null;

  /** Whether somebody called `name` more likely has a Slovak number, for a
   *  reader who is in Slovakia (`home`) or not. */
  static slovak(name: string, home: boolean): boolean {
    return NameOrigin.lead(name) > (home ? -Tuning.Home : Tuning.Away);
  }

  /** How much more Slovak than not a name is, summed over its words
   *  so that two that agree tell more than one. */
  static lead(name: string): number {
    const words = name.normalize("NFC").match(/[\p{L}\p{M}]{2,}/gu) ?? [];
    if (words.length === 0) return 0;
    const { slovak, elsewhere } = (NameOrigin.#learned ??= { slovak: new Counts(examples.slovak), elsewhere: new Counts(examples.elsewhere) });
    const score = (word: string): number => {
      const pieces = NameOrigin.pieces(word);
      const lead = pieces.reduce((sum, piece) => sum + slovak.weight(piece) - elsewhere.weight(piece), 0) / Math.sqrt(pieces.length);
      // Martin and Daniel are given names in Slovakia as well, so neither is foreign.
      return slovak.has(word) ? Math.max(lead, 0) : lead;
    };
    return words.reduce((sum, word) => sum + score(word), 0) / Math.sqrt(words.length);
  }

  static plain(word: string): string {
    return word.normalize("NFD").replace(/\p{M}/gu, "");
  }

  /** The runs of 2 to 4 letters in a word, its two ends marked. */
  static pieces(word: string): string[] {
    const marked = `^${word.toLowerCase()}$`;
    const found: string[] = [];
    for (let size = 2; size <= Tuning.Piece; size += 1) {
      for (let at = 0; at + size <= marked.length; at += 1) found.push(marked.slice(at, at + size));
    }
    return found;
  }
}
