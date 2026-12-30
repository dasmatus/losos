/* Made by scripts/graph.ts from backend/graphql/options.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Change } from "./box-types";
import type { Options, SiteSettingsSetInput } from "./options-types";

/** The settings of LosOS Cloud and LosOS Repos. */
export function siteSettings<T = Options>(options: AskOptions = {}): Promise<T> {
  return box.ask("siteSettings", "query siteSettings { siteSettings { available version options { name group editor { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values reason } reason } reason } reason } nixType description default defaultText current danger fixed readOnly hidden set needs managed perBox ownerOnly } stray { key value } excluded } }", {}, options);
}

/** Every losos.* option with its kind, default, description and the value overrides.nix sets now. */
export function optionsList<T = Options>(options: AskOptions = {}): Promise<T> {
  return box.ask("optionsList", "query optionsList { optionsList { available version options { name group editor { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values inner { kind pattern form min max values reason } reason } reason } reason } nixType description default defaultText current danger fixed readOnly hidden set needs managed perBox ownerOnly } stray { key value } excluded } }", {}, options);
}

/** Change settings of LosOS Cloud and LosOS Repos, each a Nix literal or null for the default, and rebuild. A name has a dot in it, which GraphQL takes only in a variable: `mutation($input: SiteSettingsSetInput!)`. */
export function siteSettingsSet<T = Change>(given: { input: SiteSettingsSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("siteSettingsSet", "mutation siteSettingsSet($input: SiteSettingsSetInput!) { siteSettingsSet(input: $input) { job commit } }", given, options);
}
