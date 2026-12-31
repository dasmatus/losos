/* Made by scripts/graph.ts from backend/graphql/mason.graphql: change that. */

export interface LanguageServers {
  /** The release of the registry the box read last; null before the first. */
  release: string | null;
  servers: LanguageServer[];
}

export interface LanguageServer {
  /** Its name in Mason's registry. */
  name: string;
  languages: string[];
  /** The version the registry names. */
  newest: string | null;
  /** Whether it can run in a browser. Most are programs for Linux, macOS and Windows. */
  browser: boolean;
  /** `running` while it is fetched, `done` or `failed`; null when it was never asked for. */
  state: string | null;
  /** The version this box keeps. */
  version: string | null;
  /** Why it is not there, or why the newest version is not. */
  message: string | null;
}

export interface LanguageServerStarted {
  state: string;
}
