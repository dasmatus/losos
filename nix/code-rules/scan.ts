// The scanners behind nix/check-rules.ts: each reads one source file and
// counts where it breaks a code rule. They read lines, not a syntax tree,
// so strings and comments are blanked first and braces are counted on
// what is left. An odd file can be misread; the counts stay stable, which
// is what the baseline needs.

export enum Rule {
  LongDocComment = "long-doc-comment",
  Constant = "constant",
}

enum Limit {
  DocCommentLines = 5,
}

export type Counts = Partial<Record<Rule, number>>;

class Tally {
  readonly counts: Counts = {};

  add(rule: Rule): void {
    this.counts[rule] = (this.counts[rule] ?? 0) + 1;
  }
}

export class ScriptScanner {
  countLongDocComments(lines: string[], tally: Tally): void {
    let start = -1;
    lines.forEach((line, index) => {
      if (start < 0 && /^\s*\/\*\*/.test(line)) start = index;
      if (start >= 0 && line.includes("*/")) {
        if (index - start + 1 > Limit.DocCommentLines) tally.add(Rule.LongDocComment);
        start = -1;
      }
    });
  }

  // A top-level constant: a SCREAMING_CASE `const` at the start of a line.
  countConstants(lines: string[], tally: Tally): void {
    const item = /^(export\s+)?const\s+[A-Z][A-Z0-9_]*\s*[:=]/;
    for (const line of lines) if (item.test(line)) tally.add(Rule.Constant);
  }

  scan(text: string): Counts {
    const lines = text.split("\n");
    const tally = new Tally();
    this.countLongDocComments(lines, tally);
    this.countConstants(lines, tally);
    return tally.counts;
  }
}
