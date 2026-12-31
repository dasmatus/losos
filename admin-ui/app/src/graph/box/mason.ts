/* Made by scripts/graph.ts from backend/graphql/mason.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { LanguageServerStarted, LanguageServers } from "./mason-types";

/** Every language server in Mason's registry, and which of them this box keeps for the browser. */
export function languageServers<T = LanguageServers>(options: AskOptions = {}): Promise<T> {
  return box.ask("languageServers", "query languageServers { languageServers { release servers { name languages newest browser state version message } } }", {}, options);
}

/** Fetch a language server for the browser to run. It is there once its `state` is `done`. */
export function languageServerInstall<T = LanguageServerStarted>(given: { name: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("languageServerInstall", "mutation languageServerInstall($name: String!) { languageServerInstall(name: $name) { state } }", given, options);
}
