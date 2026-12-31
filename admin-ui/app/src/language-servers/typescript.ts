/* The little of TypeScript's own interface that script.ts uses. The package
 * comes from the box while the page runs, so there is no import to take the
 * types from. */

export interface Snapshot {
  getText(from: number, to: number): string;
  getLength(): number;
  getChangeRange(): undefined;
}

export type Options = Record<string, unknown>;

export interface Host {
  getCompilationSettings(): Options;
  getScriptFileNames(): string[];
  getScriptVersion(name: string): string;
  getScriptSnapshot(name: string): Snapshot | undefined;
  getCurrentDirectory(): string;
  getDefaultLibFileName(options: Options): string;
  fileExists(name: string): boolean;
  readFile(name: string): string | undefined;
  directoryExists(name: string): boolean;
  getDirectories(name: string): string[];
}

export interface Service {
  provideInlayHints(
    name: string,
    span: { start: number; length: number },
    wanted: { includeInlayParameterNameHints: "literals" },
  ): { text: string; position: number }[];
}

export interface ReadConfig {
  options: Options;
  fileNames: string[];
}

export interface ConfigHost {
  useCaseSensitiveFileNames: boolean;
  readDirectory(folder: string): string[];
  fileExists(name: string): boolean;
  readFile(name: string): string | undefined;
}

export interface TypeScript {
  createLanguageService(host: Host): Service;
  getDefaultLibFileName(options: Options): string;
  readConfigFile(name: string, read: (name: string) => string | undefined): { config?: unknown };
  parseJsonConfigFileContent(config: unknown, host: ConfigHost, folder: string, given: Options, name: string): ReadConfig;
}
