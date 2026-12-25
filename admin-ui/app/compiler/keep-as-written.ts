/* Marks what the React Compiler must leave alone, as each file is bundled
 * (bundler.ts): "use no memo" at the top of a file or of one function.
 * Nobody has to remember the directive, and a new component that reads
 * hidden state is left out by the next build. */
import { HiddenState } from "./hidden-state";
import { SourceFile } from "./source-file";

enum Directive {
  NoMemo = '"use no memo";',
}

export class KeepAsWritten {
  readonly #hidden: HiddenState;
  #left = 0;
  #seen = 0;

  constructor(hidden: HiddenState) {
    this.#hidden = hidden;
  }

  static async scan(src: string): Promise<KeepAsWritten> {
    return new KeepAsWritten(await HiddenState.scan(src));
  }

  /** How many components and hooks were seen, and how many left alone. */
  get summary(): string {
    return `React Compiler: ${this.#seen - this.#left} of ${this.#seen} components and hooks compiled`;
  }

  /** `source` of `path` (below src/) with its directives. */
  mark(path: string, source: string): string {
    if (!path.endsWith(".tsx")) return source; // Bun's React Compiler reads .tsx alone
    const lines = source.split("\n");
    const names = lines.map((line) => SourceFile.declared(line)?.name ?? "").filter((name) => /^(?:use)?[A-Z]/.test(name));
    this.#seen += names.length;
    const readers = this.#hidden.liveFile(path) === null ? this.#hidden.readers(path) : null;
    if (readers === null) {
      this.#left += names.length;
      return `${Directive.NoMemo}\n${source}`;
    }
    for (const name of readers.keys()) {
      const body = KeepAsWritten.bodyLine(lines, name);
      if (body === -1) {
        this.#left += names.length;
        return `${Directive.NoMemo}\n${source}`;
      }
      lines[body] = `${lines[body]} ${Directive.NoMemo}`;
    }
    this.#left += readers.size;
    return lines.join("\n");
  }

  /** The line that opens the function's body, or -1 when it is not plain. */
  static bodyLine(lines: readonly string[], name: string): number {
    const start = lines.findIndex((line) => SourceFile.declared(line)?.name === name);
    for (let at = start; at !== -1 && at < lines.length; at++) {
      if (at > start && SourceFile.declared(lines[at]!) !== null) return -1;
      if (/^\S.*\)(?:: [^={}]+)? (?:=> )?\{$|^(?:\)|\}\)|\}: .+\)|\}: \{)(?:: [^={}]+)? (?:=> )?\{$/.test(lines[at]!)) return at;
    }
    return -1;
  }
}
