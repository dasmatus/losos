/* A repository's files as TypeScript looks for them: the code under /code/,
 * TypeScript's own library under /lib/, and the repository's packages also
 * under /code/node_modules/, where an import of one is looked up. */

enum Top {
  Code = "/code",
  Library = "/lib",
}

export class ScriptFiles {
  readonly #code: Map<string, string>;
  readonly #library: Map<string, string>;
  readonly #folders = new Set<string>([Top.Code, `${Top.Code}/node_modules`]);
  /** The folder of each package, by its name. */
  readonly #packages = new Map<string, string>();

  constructor(code: Map<string, string>, library: Map<string, string>) {
    this.#code = code;
    this.#library = library;
    for (const [path, text] of code) {
      for (let at = path.lastIndexOf("/"); at > 0; at = path.lastIndexOf("/", at - 1)) this.#folders.add(`${Top.Code}/${path.slice(0, at)}`);
      const name = /(?:^|\/)package\.json$/u.test(path) ? packageName(text) : undefined;
      if (name !== undefined) this.#packages.set(name, path.slice(0, -"/package.json".length));
    }
  }

  nameOf(path: string): string {
    return `${Top.Code}/${path}`;
  }

  libraryName(file: string): string {
    return `${Top.Library}/${file.slice(file.lastIndexOf("/") + 1)}`;
  }

  read(name: string): string | undefined {
    if (name.startsWith(`${Top.Library}/`)) return this.#library.get(name.slice(Top.Library.length + 1));
    return this.#code.get(this.#real(name).slice(Top.Code.length + 1));
  }

  hasFolder(name: string): boolean {
    return this.#folders.has(this.#real(name).replace(/\/$/u, ""));
  }

  /** The names of all code under a folder. */
  under(folder: string): string[] {
    const start = `${folder.replace(/\/$/u, "")}/`;
    return [...this.#code.keys()].map((path) => this.nameOf(path)).filter((name) => name.startsWith(start));
  }

  /** The nearest tsconfig.json or jsconfig.json above a file. */
  configFor(name: string): string | undefined {
    for (let at = name.lastIndexOf("/"); at >= Top.Code.length; at = name.lastIndexOf("/", at - 1)) {
      for (const file of ["tsconfig.json", "jsconfig.json"]) {
        const config = `${name.slice(0, at)}/${file}`;
        if (this.read(config) !== undefined) return config;
      }
    }
    return undefined;
  }

  /** Where a file of one of the repository's own packages really is. */
  #real(name: string): string {
    const within = `${Top.Code}/node_modules/`;
    if (!name.startsWith(within)) return name;
    const parts = name.slice(within.length).split("/");
    const length = parts[0]?.startsWith("@") === true ? 2 : 1;
    const folder = this.#packages.get(parts.slice(0, length).join("/"));
    return folder === undefined ? name : [Top.Code, folder, ...parts.slice(length)].join("/");
  }
}

function packageName(text: string): string | undefined {
  try {
    const { name } = JSON.parse(text) as { name?: unknown };
    return typeof name === "string" ? name : undefined;
  } catch {
    return undefined;
  }
}
