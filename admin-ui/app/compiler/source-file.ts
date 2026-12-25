/* One file of src/, cut into its top-level declarations by the shape of
 * its lines: a declaration starts in the first column and runs to the next
 * one. That is enough to say which names a function mentions. */

enum Pattern {
  Declaration = String.raw`^(?:export )?(?:default )?(?:async )?(?:abstract )?(let|const|function|class) +(\w+)`,
  OtherStart = String.raw`^(?:import|export|type|interface|enum|declare)\b`,
  NamedImport = String.raw`^import (?:type )?(?:(\w+),? ?)?(?:\{([^}]*)\} )?from "([^"]+)"`,
  Namespace = String.raw`^import (?:type )?\* as (\w+) from "([^"]+)"`,
  ReExport = String.raw`^export \{([^}]*)\} from "([^"]+)"`,
  ReExportAll = String.raw`^export \* from "([^"]+)"`,
  Mutation = String.raw`(?:\.(?:set|add|delete|clear|push|splice|shift|unshift|pop)\(|(?:\.\w+|\[[^\]]+\]) (?:\?\?|\+|-)?= )`,
  Collection = String.raw`^(?:export )?const \w+[^=]*= (?:new |\[|\{)`,
  DefaultExport = String.raw`^export default (?:async )?(?:function |class )?(\w+)`,
  /** `const x = store(0)`, and a function that keeps a variable for its result. */
  Made = String.raw`^(?:export )?const \w+[^=]*= (\w+)(?:<[^\n]*>)?\(`,
  Maker = String.raw`^(?:export )?function [\s\S]*\n  let \w+[\s\S]*\n  return \{`,
  LiveClass = String.raw`^  (?!constructor)[^\n]*\{(?:\n(?:    [^\n]*\n|\n)*?    )?[^\n]*this\.#?\w+(?:[.\w[\]#]*)(?: (?:\?\?|\|\||\+|-)?= |\+\+|--|\.(?:set|add|delete|clear|push|splice|shift|unshift|pop)\()`,
}

export type Imported = { from: string; name: string };

export class SourceFile {
  readonly #path: string;
  readonly #text: string;
  readonly #blocks = new Map<string, string>();
  readonly #imports = new Map<string, Imported>();
  readonly #reExports = new Map<string, Imported>();
  readonly #reExportsAll: string[] = [];
  readonly #state = new Set<string>();
  readonly #classes = new Set<string>();

  constructor(path: string, source: string) {
    this.#path = path;
    this.#text = SourceFile.withoutComments(source);
    this.#cut();
    this.#readImports();
    this.#findState();
  }

  get path() { return this.#path; }
  get blocks(): ReadonlyMap<string, string> { return this.#blocks; }
  get imports(): ReadonlyMap<string, Imported> { return this.#imports; }
  get reExports(): ReadonlyMap<string, Imported> { return this.#reExports; }
  get reExportsAll(): readonly string[] { return this.#reExportsAll; }
  /** Names declared here whose value changes after the module has loaded. */
  get state(): ReadonlySet<string> { return this.#state; }
  get classes(): ReadonlySet<string> { return this.#classes; }

  /** A class whose methods change the object they are called on. */
  hasLiveClass(name: string): boolean {
    const block = this.#blocks.get(name) ?? "";
    if (!this.#classes.has(name) || /^[^{]* extends (?:\w*Error|(?:React\.)?(?:Pure)?Component)\b/.test(block)) return false;
    return new RegExp(Pattern.LiveClass, "m").test(block);
  }

  /** Comments name functions without calling them; "image/*" is no comment. */
  static withoutComments(source: string): string {
    return source.replace(/(^|[\s{(])\/\*[\s\S]*?\*\//g, "$1").replace(/(^|\s)\/\/.*$/gm, "$1");
  }

  /** The name a line of source declares, if it starts a declaration. */
  static declared(line: string): { kind: string; name: string } | null {
    const found = new RegExp(Pattern.Declaration).exec(line);
    return found === null ? null : { kind: found[1]!, name: found[2]! };
  }

  #cut(): void {
    let name = "";
    for (const line of this.#text.split("\n")) {
      const start = SourceFile.declared(line);
      if (start !== null) {
        name = start.name;
        if (start.kind === "let") this.#state.add(name);
        if (start.kind === "class") this.#classes.add(name);
      } else if (new RegExp(Pattern.OtherStart).test(line)) name = "";
      if (name !== "") this.#blocks.set(name, `${this.#blocks.get(name) ?? ""}${line}\n`);
    }
  }

  #readImports(): void {
    const each = (pattern: Pattern) => this.#text.matchAll(new RegExp(pattern, "gm"));
    for (const [, whole, names, from] of each(Pattern.NamedImport)) {
      if (whole !== undefined) this.#imports.set(whole, { from: from!, name: "default" });
      for (const [local, name] of SourceFile.names(names)) this.#imports.set(local, { from: from!, name });
    }
    for (const [, local, from] of each(Pattern.Namespace)) this.#imports.set(local!, { from: from!, name: "*" });
    for (const [, names, from] of each(Pattern.ReExport)) {
      for (const [local, name] of SourceFile.names(names)) this.#reExports.set(local, { from: from!, name });
    }
    for (const [, name] of each(Pattern.DefaultExport)) this.#reExports.set("default", { from: "", name: name! });
    for (const [, from] of each(Pattern.ReExportAll)) this.#reExportsAll.push(from!);
  }

  /** `a, type b, c as d` as [local name, exported name]. */
  static names(list: string | undefined): [string, string][] {
    const parts = (list ?? "").split(",").map((part) => part.trim().replace(/^type /, ""));
    return parts.filter((part) => part !== "").map((part) => {
      const [name, local] = part.split(" as ");
      return [local ?? name!, name!];
    });
  }

  #findState(): void {
    for (const [name, block] of this.#blocks) {
      const maker = new RegExp(Pattern.Made).exec(block)?.[1] ?? "";
      if (new RegExp(Pattern.Maker).test(this.#blocks.get(maker) ?? "")) this.#state.add(name);
      if (!new RegExp(Pattern.Collection).test(block)) continue;
      if (new RegExp(`(?<![.\\w])${name}${Pattern.Mutation}`).test(this.#text)) this.#state.add(name);
    }
  }
}
