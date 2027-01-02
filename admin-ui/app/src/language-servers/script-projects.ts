import type { ScriptFiles } from "./script-files";
import type { Host, ReadConfig, Service, TypeScript } from "./typescript";

/* One language service for each tsconfig.json. A service reads the files it
 * was asked about, what those import, and the declarations its config names,
 * not every file of the project: that is seconds less for the same names. */

interface Project {
  service: Service;
  asked: Set<string>;
}

export class ScriptProjects {
  readonly #ts: TypeScript;
  readonly #files: ScriptFiles;
  readonly #projects = new Map<string, Project>();

  constructor(ts: TypeScript, files: ScriptFiles) {
    this.#ts = ts;
    this.#files = files;
  }

  /** The service for a file. */
  of(name: string): Service {
    const config = this.#files.configFor(name) ?? "";
    let project = this.#projects.get(config);
    if (project === undefined) {
      const { options, fileNames } = this.#read(config);
      const asked = new Set(fileNames.filter((file) => file.endsWith(".d.ts")));
      project = { asked, service: this.#ts.createLanguageService(this.#host(options, asked)) };
      this.#projects.set(config, project);
    }
    project.asked.add(name);
    return project.service;
  }

  #read(config: string): ReadConfig {
    const files = this.#files;
    const given = { allowJs: true, noEmit: true, skipLibCheck: true, types: [] };
    if (config === "") return { options: given, fileNames: [] };
    const read = (name: string) => files.read(name);
    const host = {
      useCaseSensitiveFileNames: true,
      readDirectory: (folder: string) => files.under(folder),
      fileExists: (name: string) => files.read(name) !== undefined,
      readFile: read,
    };
    const folder = config.slice(0, config.lastIndexOf("/"));
    const said = this.#ts.readConfigFile(config, read).config ?? {};
    const parsed = this.#ts.parseJsonConfigFileContent(said, host, folder, {}, config);
    return { ...parsed, options: { ...parsed.options, ...given } };
  }

  #host(options: ReadConfig["options"], asked: Set<string>): Host {
    const files = this.#files;
    return {
      getCompilationSettings: () => options,
      getScriptFileNames: () => [...asked],
      getScriptVersion: () => "1",
      getScriptSnapshot: (name) => {
        const text = files.read(name);
        if (text === undefined) return undefined;
        return { getText: (from, to) => text.slice(from, to), getLength: () => text.length, getChangeRange: () => undefined };
      },
      getCurrentDirectory: () => "/code",
      getDefaultLibFileName: (given) => files.libraryName(this.#ts.getDefaultLibFileName(given)),
      fileExists: (name) => files.read(name) !== undefined,
      readFile: (name) => files.read(name),
      directoryExists: (name) => files.hasFolder(name),
      getDirectories: () => [],
    };
  }
}
