/* Made by scripts/graph.ts from backend/graphql/apps.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { AppCompose, AppComposeCheckInput, AppRemoveInput, Apps, ComposeAppInput, ComposeVerdict, InstalledApp, ServicesStatus } from "./apps-types";

/** The apps installed on the box, and whether anything can be installed. */
export function appsList<T = Apps>(options: AskOptions = {}): Promise<T> {
  return box.ask("appsList", "query appsList { appsList { available reason apps { release kind title runAs frontPort appPort phase message updatedAt } } }", {}, options);
}

/** How every app and store service on the box is doing now, and where its page is. */
export function servicesStatus<T = ServicesStatus>(options: AskOptions = {}): Promise<T> {
  return box.ask("servicesStatus", "query servicesStatus { servicesStatus { services { key kind id name runAs state message frontPort } } }", {}, options);
}

/** An app's Compose file and the files beside it, which may hold secrets, and the last version that ran when this one does not. */
export function appCompose<T = AppCompose>(given: { release: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("appCompose", "query appCompose($release: String!) { appCompose(release: $release) { release title compose files revision worked { compose files } } }", given, options);
}

/** Install an app from a Compose file in the LosOS app format, or change one installed that way under the same name. */
export function appInstallCompose<T = InstalledApp>(given: { input: ComposeAppInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("appInstallCompose", "mutation appInstallCompose($input: ComposeAppInput!) { appInstallCompose(input: $input) { release kind title runAs frontPort appPort phase message updatedAt } }", given, options);
}

/** Check a Compose file the way appInstallCompose would, and save nothing. */
export function appComposeCheck<T = ComposeVerdict>(given: { input: AppComposeCheckInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("appComposeCheck", "mutation appComposeCheck($input: AppComposeCheckInput!) { appComposeCheck(input: $input) { problem port } }", given, options);
}

/** Take an app off the box. Its files stay, so installing it again finds them. */
export function appRemove<T = InstalledApp>(given: { input: AppRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("appRemove", "mutation appRemove($input: AppRemoveInput!) { appRemove(input: $input) { release kind title runAs frontPort appPort phase message updatedAt } }", given, options);
}
