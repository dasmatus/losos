/* The words of a message the model is asked about. An account's address and
 * a link are not prose, and the model reads both as a password. One or two
 * words alone say too little for it; the rules (rules.ts) still read them. */

/** What a message holds besides prose. */
enum Aside {
  Account = "@[a-z0-9._=/+-]+(?::[a-z0-9.-]+(?::\\d+)?)?(?![\\p{L}\\p{N}_])",
  Link = "https?://\\S+",
}

/** The fewest words the model is asked about. */
enum Fewest {
  Words = 3,
}

export class Prose {
  /** `text` without accounts and links, or "" when too little is left. */
  static of(text: string): string {
    const words = text
      .replace(new RegExp(Aside.Link, "giu"), " ")
      .replace(new RegExp(`(?<![\\p{L}\\p{N}_])${Aside.Account}`, "giu"), " ")
      .split(/\s+/u)
      .filter((word) => /[\p{L}\p{N}]/u.test(word));
    return words.length < Fewest.Words ? "" : words.join(" ");
  }
}
