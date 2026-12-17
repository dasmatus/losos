/* What else turns into a bar while presenting (lib/presenting.ts), on top
 * of lib/sensitive.ts's checked details: email addresses, phone numbers,
 * and long runs of letters and digits that read like a key, a token or a
 * wallet address (an Ethereum 0x address, a Solana, Bitcoin or Monero
 * address, an API key). These are guessed by shape, so they are hidden only
 * while presenting and never asked about before sending. */

import { detailSpans } from "@/lib/sensitive";

export interface Span {
  start: number;
  end: number;
}

class Shapes {
  static email(): RegExp {
    return /[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}/g;
  }

  /** A run that starts with + or a digit, at least eight digits in all. */
  static phone(): RegExp {
    return /\+?\d[\d ().\-/]{6,}\d/g;
  }

  /** 15.12.2026, 2026-12-15, 12/15/2026: eight digits, but a date. */
  static isPhone(run: string): boolean {
    if (/^\d{1,4}[-./]\d{1,2}[-./]\d{1,4}$/.test(run)) return false;
    return run.replace(/\D/g, "").length >= 8;
  }

  /** 32 or more of A-Z, a-z, 0-9, _ and -, with a letter and a digit. */
  static key(): RegExp {
    return /[A-Za-z0-9_-]{32,}/g;
  }

  static spans(text: string): Span[] {
    const out: Span[] = [];
    const add = (m: RegExpMatchArray, keep: boolean) => {
      if (keep) out.push({ start: m.index ?? 0, end: (m.index ?? 0) + m[0].length });
    };
    for (const m of text.matchAll(Shapes.email())) add(m, true);
    for (const m of text.matchAll(Shapes.phone())) add(m, Shapes.isPhone(m[0]));
    for (const m of text.matchAll(Shapes.key())) add(m, /[A-Za-z]/.test(m[0]) && /\d/.test(m[0]));
    return out;
  }
}

/** Every span of `text` to hide while presenting, in order, merged where
 *  two overlap. */
export function presentingSpans(text: string): Span[] {
  const all = [...detailSpans(text), ...Shapes.spans(text)].sort((a, b) => a.start - b.start);
  const merged: Span[] = [];
  for (const span of all) {
    const last = merged[merged.length - 1];
    if (last !== undefined && span.start <= last.end) last.end = Math.max(last.end, span.end);
    else merged.push({ start: span.start, end: span.end });
  }
  return merged;
}
