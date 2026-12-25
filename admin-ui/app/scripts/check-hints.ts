#!/usr/bin/env bun
// check-hints: no grey helper text in the LosOS pages.
//
//   bun scripts/check-hints.ts            (from admin-ui/app)
//
// An explanation is a hint (src/components/hint.tsx): a tooltip at the
// pointer, with the salmon cursor, never a grey line under a title. This
// refuses any element drawn in `text-muted` or `text-faint` whose text is a
// message (`t("…")`) that explains: its key's last part names an
// explanation (hint, help, detail, summary, intro, lead, note, body, how,
// why, about, tip, caption, description, private) and its English text is a
// sentence (four words or more, or a stop at its end); or whose text is a
// value named like one (`{item.summary}`, `{hint}`); and any settings row
// (`<RowText>`) whose `detail` is such a message, since `hint` is the
// row's explanation and `detail` its value. A time, a size, a
// count, a name, a status or an empty list may stay grey; an explanation
// may not.
// FieldDescription, ItemDescription, EmptyDescription and LabelHint are
// hints already (src/components/hint-scope.tsx).
//
// The pre-commit hook and `bun run build` run this, so the hook, CI and the
// Nix package all refuse new grey helper text.
//
// scripts/check-hints.json counts what each file still had when the rule
// came in. A file may only go down; `--update` writes the counts again
// after a file is cleaned up, and drops the files that reached zero.

import { MESSAGES } from "../src/i18n/index.ts";

/** The grey elements of the admin UI's source whose text explains. */
class HintCheck {
  readonly #grey = /(?<![\w:/-])text-(?:muted|faint)(?![\w-])/;
  readonly #messageKey = /\bt\(\s*["'`]([\w.-]+)["'`]/g;
  readonly #opening = /<([a-z][\w.]*|RowText)\b/g;
  readonly #explaining =
    /(?:hint|help|detail|summary|intro|lead|note|body|how|why|about|tip|caption|description|desc|explain|private|privacy)\w*$/i;
  readonly #explainingValue =
    /\{\s*[\w.?!]*?\b(?:hint|help|summary|intro|lead|note|description|desc|explanation)\s*\}/i;
  readonly #catalogue = MESSAGES as Record<string, { en: string | { other: string } }>;

  /** Whether a message explains: an explaining key and a sentence's text. */
  isSentence(key: string): boolean {
    if (!this.#explaining.test(key.split(".").pop() ?? "")) return false;
    const entry = this.#catalogue[key];
    if (entry === undefined) return false;
    const text = (typeof entry.en === "string" ? entry.en : entry.en.other).trim();
    return /[.!?…:]["”')]?$/.test(text) || text.split(/\s+/).length >= 4;
  }

  /** Where the tag that starts at `start` ends: the `>` outside braces,
   *  quotes and template strings. */
  tagEnd(source: string, start: number): number {
    let depth = 0;
    let quote = "";
    for (let i = start; i < source.length; i += 1) {
      const c = source[i];
      if (quote !== "") {
        if (c === "\\") i += 1;
        else if (c === quote) quote = "";
      } else if (c === '"' || c === "'" || c === "`") quote = c;
      else if (c === "{") depth += 1;
      else if (c === "}") depth -= 1;
      else if (c === ">" && depth === 0) return i;
    }
    return source.length;
  }

  /** The text an element says itself: up to its closing tag for an inline
   *  element or a paragraph, up to its first child for a container. */
  ownText(source: string, name: string, end: number): string {
    const next = source.indexOf("<", end + 1);
    const close = source.indexOf(`</${name}>`, end);
    if (name === "div" || name === "section" || name === "ul" || close === -1) {
      return source.slice(end + 1, next === -1 ? undefined : next);
    }
    return source.slice(end + 1, close);
  }

  /** The text with every Hint and HintMark tag taken out: words handed to
   *  a hint are not grey text, wherever the hint sits. */
  withoutHints(text: string): string {
    let out = text;
    for (let at = out.search(/<Hint(?:Mark)?\b/); at !== -1; at = out.search(/<Hint(?:Mark)?\b/)) {
      out = out.slice(0, at) + out.slice(this.tagEnd(out, at) + 1);
    }
    return out;
  }

  findings(file: string, source: string): string[] {
    const out: string[] = [];
    for (const match of source.matchAll(this.#opening)) {
      const start = match.index;
      const end = this.tagEnd(source, start);
      const tag = source.slice(start, end + 1);
      if (match[1] === "RowText") {
        const detail = [...tag.matchAll(/\bdetail=\{t\(\s*"([\w.-]+)"/g)].map((found) => found[1]).find((key) => this.isSentence(key));
        if (detail !== undefined) out.push(`${file}:${source.slice(0, start).split("\n").length}: row detail "${detail}" explains: pass it as hint`);
        continue;
      }
      if (!this.#grey.test(tag) || tag.endsWith("/>")) continue;
      const body = this.withoutHints(this.ownText(source, match[1], end));
      const said =
        [...body.matchAll(this.#messageKey)].map((found) => found[1]).find((key) => this.isSentence(key)) ??
        body.match(this.#explainingValue)?.[0];
      if (said === undefined) continue;
      const line = source.slice(0, start).split("\n").length;
      out.push(`${file}:${line}: grey explanation "${said}": put it in a <Hint> (components/hint.tsx)`);
    }
    return out;
  }

  async run(update: boolean): Promise<void> {
    const root = new URL("..", import.meta.url).pathname;
    const baseline = Bun.file(`${root}scripts/check-hints.json`);
    const allowed = (await baseline.json()) as Record<string, number>;
    const found = new Map<string, string[]>();
    for await (const file of new Bun.Glob("src/**/*.tsx").scan({ cwd: root })) {
      const lines = this.findings(file, await Bun.file(`${root}${file}`).text());
      if (lines.length > 0) found.set(file, lines);
    }
    if (update) {
      const counts = Object.fromEntries([...found].sort().map(([file, lines]) => [file, lines.length]));
      await Bun.write(baseline, `${JSON.stringify(counts, null, 2)}\n`);
      console.log(`check-hints: ${found.size} file(s) still explain in grey`);
      return;
    }
    const errors = [...found]
      .filter(([file, lines]) => lines.length > (allowed[file] ?? 0))
      .flatMap(([, lines]) => lines);
    if (errors.length > 0) {
      console.error(errors.sort().join("\n"));
      throw new Error(`check-hints: new grey helper text; see src/components/hint.tsx`);
    }
    console.log("check-hints: no new grey helper text");
  }
}

await new HintCheck().run(Bun.argv.includes("--update"));
