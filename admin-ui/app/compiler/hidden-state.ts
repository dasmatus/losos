/* Finds the functions whose answer depends on something React is not told
 * about: a variable of a module, the browser's storage, the clock. The
 * React Compiler keeps a call's result until its arguments change, so a
 * component that calls one of these would go on showing the old answer. */
import { RenderText } from "./render-text";
import { SourceFile, type Imported } from "./source-file";

enum Outside {
  Browser = String.raw`\b(?:Date\.now\(|new Date\(\)|performance\.now|Math\.random|crypto\.(?:random|getRandom)|localStorage|sessionStorage|navigator\.onLine|Notification\.permission|matchMedia|window\.(?:location(?!\.(?:origin|host))|inner|history|scroll)|document\.(?:activeElement|visibilityState|fullscreenElement|hidden|title|cookie|documentElement|querySelector|getElementById))|(?<![.\w])location\.(?!origin|host)`,
  /** Libraries whose objects change in place. */
  LivePackage = String.raw`^(?:matrix-js-sdk|yjs|y-|prosemirror-|@codemirror/|d3-force|openpgp)`,
  /** Parts of the UI built on one object that changes in place. */
  LiveFolder = String.raw`^(?:chat|lab|calls|voice)/`,
}

export class HiddenState {
  readonly #files = new Map<string, SourceFile>();
  /** `file#name` of each function found, and what it reads. */
  readonly #found = new Map<string, string>();

  constructor(sources: ReadonlyMap<string, string>) {
    for (const [path, source] of sources) this.#files.set(path, new SourceFile(path, source));
    while (this.#spread()) { /* until nothing new is found */ }
  }

  static async scan(src: string): Promise<HiddenState> {
    const sources = new Map<string, string>();
    for await (const path of new Bun.Glob("**/*.{ts,tsx}").scan(src)) {
      sources.set(path.replaceAll("\\", "/"), await Bun.file(`${src}/${path}`).text());
    }
    return new HiddenState(sources);
  }

  static isHook(name: string): boolean {
    return /^use[A-Z]/.test(name);
  }

  static isComponent(file: SourceFile, name: string): boolean {
    return /^[A-Z]/.test(name) && file.path.endsWith(".tsx") && !file.classes.has(name);
  }

  /** Why the whole of `path` must stay as written, or null. */
  liveFile(path: string): string | null {
    const file = this.#files.get(path);
    if (file === undefined) return "not in src/";
    if (new RegExp(Outside.LiveFolder).test(path)) return "live folder";
    for (const [local, imported] of file.imports) {
      if (new RegExp(Outside.LivePackage).test(imported.from)) return imported.from;
      const owner = this.#origin(file, imported);
      if (owner?.file.hasLiveClass(owner.name)) return `${local}, an object that changes`;
    }
    for (const name of file.classes) if (file.hasLiveClass(name)) return `${name}, an object that changes`;
    return null;
  }

  /** The hooks and components of `path` that read hidden state, with why. */
  readers(path: string): Map<string, string> {
    const out = new Map<string, string>();
    const file = this.#files.get(path);
    if (file === undefined) return out;
    for (const [name, block] of file.blocks) {
      if (!HiddenState.isHook(name) && !/^[A-Z]/.test(name)) continue;
      const why = this.#reads(file, name, block);
      if (why !== null) out.set(name, why);
    }
    return out;
  }

  #spread(): boolean {
    const before = this.#found.size;
    for (const file of this.#files.values()) {
      for (const [name, block] of file.blocks) {
        const key = `${file.path}#${name}`;
        if (this.#found.has(key) || HiddenState.isHook(name)) continue;
        if (RenderText.answersLater(block)) continue;
        // React draws a component again when a hook of its own says so. One
        // without a hook waits for its parent, so the parent is left out too.
        if (HiddenState.isComponent(file, name) && /\buse[A-Z]\w*\(/.test(block)) continue;
        const why = file.state.has(name) ? `${name}, which changes` : this.#reads(file, name, block);
        if (why !== null) this.#found.set(key, why);
      }
    }
    return this.#found.size > before;
  }

  #reads(file: SourceFile, name: string, whole: string): string | null {
    const block = RenderText.of(whole);
    const outside = new RegExp(Outside.Browser).exec(block);
    if (outside !== null) return outside[0];
    for (const word of new Set(block.match(/(?<![\w"'-]|(?<!\.\.)\.)[A-Za-z_]\w*\b(?!["':])/g) ?? [])) {
      if (word === name || HiddenState.isHook(word)) continue;
      const why = this.#foundAs(file, word);
      if (why !== null && !HiddenState.#ownName(block, word)) return `${word} > ${why}`;
    }
    return null;
  }

  /** `const t = useT()` or a parameter `t: ...` hides the module's `t`. */
  static #ownName(block: string, word: string): boolean {
    const signature = /^[^\n]*(?:\n(?![^\n]*\{$)[^\n]*)*?(?=\{$|\{\n|=>)/.exec(block)?.[0] ?? "";
    return new RegExp(`(?:const|let) (?:\\w+, )?${word}\\b`).test(block.slice(1)) || new RegExp(`[({,]\\s*${word}\\??\\s*[:,}]`).test(signature);
  }

  #foundAs(file: SourceFile, word: string): string | null {
    const imported = file.imports.get(word);
    if (imported === undefined) return this.#found.get(`${file.path}#${word}`) ?? null;
    if (imported.name === "*") return this.#anyOf(this.#resolve(file.path, imported.from));
    const origin = this.#origin(file, imported);
    return origin === null ? null : this.#found.get(`${origin.file.path}#${origin.name}`) ?? null;
  }

  #anyOf(path: string | null): string | null {
    if (path === null) return null;
    for (const [key, why] of this.#found) if (key.startsWith(`${path}#`)) return why;
    return null;
  }

  /** The file that declares an imported name, through any re-exports. */
  #origin(from: SourceFile, imported: Imported): { file: SourceFile; name: string } | null {
    const path = imported.from === "" ? from.path : this.#resolve(from.path, imported.from);
    const file = path === null ? undefined : this.#files.get(path);
    if (file === undefined) return null;
    if (file.blocks.has(imported.name)) return { file, name: imported.name };
    const again = file.reExports.get(imported.name);
    if (again !== undefined) return this.#origin(file, again);
    for (const next of file.reExportsAll) {
      const found = this.#origin(file, { from: next, name: imported.name });
      if (found !== null) return found;
    }
    return null;
  }

  #resolve(from: string, spec: string): string | null {
    if (!spec.startsWith("@/") && !spec.startsWith(".")) return null;
    const base = spec.startsWith("@/") ? spec.slice(2) : new URL(spec, `file:///${from}`).pathname.slice(1);
    const tried = ["", ".ts", ".tsx", "/index.ts", "/index.tsx"].map((end) => `${base}${end}`);
    return tried.find((path) => this.#files.has(path)) ?? null;
  }
}
