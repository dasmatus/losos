/* The emoji picker's data: every emoji in Unicode's order with its group
 * and skin tones, and its name and search words in the page's language.
 * The lists are a few hundred kilobytes, so they arrive as their own
 * chunks the first time a picker opens, never with the page. English
 * words always come along, so "thumbs" finds 👍 in Slovak and German too. */

import * as React from "react";
import type { Locale } from "@/lib/i18n";

/** Unicode's emoji groups in the order the picker shows them. */
export enum Group {
  Smileys,
  People,
  Nature,
  Food,
  Travel,
  Activities,
  Objects,
  Symbols,
  Flags,
}

export interface Emoji {
  emoji: string;
  group: Group;
  /** Light to dark, when the emoji takes a skin tone. */
  tones: readonly string[] | null;
  name: string;
  /** Name and words in the page's language and English, folded for search. */
  haystack: string;
}

type Row = [string, number] | [string, number, string[]];

async function wordsFor(locale: Locale): Promise<string[]> {
  switch (locale) {
    case "sk":
      return (await import("./data/sk.json")).default;
    case "de":
      return (await import("./data/de.json")).default;
    default:
      return (await import("./data/en.json")).default;
  }
}

/** Lower case without accents, so "usmev" finds "úsmev". */
export function fold(text: string): string {
  return text.normalize("NFD").replace(/\p{Mn}/gu, "").toLowerCase();
}

export async function loadEmoji(locale: Locale): Promise<Emoji[]> {
  const [{ default: data }, local, english] = await Promise.all([import("./data/emoji.json"), wordsFor(locale), wordsFor("en")]);
  return (data.list as Row[]).map(([emoji, group, tones], index) => {
    const [name = emoji, words = ""] = (local[index] ?? "").split("\t");
    const englishLine = locale === "en" ? "" : (english[index] ?? "").replaceAll("\t", "|");
    return { emoji, group: group as Group, tones: tones ?? null, name, haystack: fold(`${name}|${words}|${englishLine}`) };
  });
}

/** The list for the page's language, once it has loaded. */
export function useEmoji(locale: Locale): Emoji[] | null {
  const [list, setList] = React.useState<{ locale: Locale; list: Emoji[] } | null>(null);
  React.useEffect(() => {
    let live = true;
    void loadEmoji(locale).then((next) => {
      if (live) setList({ locale, list: next });
    });
    return () => {
      live = false;
    };
  }, [locale]);
  return list?.locale === locale ? list.list : null;
}

/** Every word of the query starts a word of the emoji's; names first. */
export function search(list: readonly Emoji[], query: string): Emoji[] {
  const words = fold(query).split(/\s+/u).filter((w) => w !== "");
  if (words.length === 0) return [];
  const hits = list.filter((item) => words.every((word) => item.haystack.startsWith(word) || item.haystack.includes(` ${word}`) || item.haystack.includes(`|${word}`)));
  const byName = (item: Emoji): number => (fold(item.name).startsWith(words[0] ?? "") ? 0 : 1);
  return hits.sort((a, b) => byName(a) - byName(b));
}

/** The emoji as it is put in: in the chosen tone when it takes one. */
export function toned(item: Emoji, tone: number): string {
  return tone > 0 && item.tones !== null ? (item.tones[tone - 1] ?? item.emoji) : item.emoji;
}
