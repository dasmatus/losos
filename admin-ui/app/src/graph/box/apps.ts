/* Made by scripts/graph.ts from backend/graphql/apps.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { AppRemoveInput, Apps, ComposeAppInput, InstalledApp, ServicesStatus } from "./apps-types";

/** The apps installed on the box, and whether anything can be installed. */
export function appsList<T = Apps>(options: AskOptions = {}): Promise<T> {
  return box.ask("appsList", "query appsList { appsList { available reason apps { release kind title runAs frontPort appPort phase message updatedAt } } }", {}, options);
}

/** How every app and store service on the box is doing now, and where its page is. */
export function servicesStatus<T = ServicesStatus>(options: AskOptions = {}): Promise<T> {
  return box.ask("servicesStatus", "query servicesStatus { servicesStatus { services { key kind id name runAs state message frontPort } } }", {}, options);
}

/** Install an app from a Compose file in the LosOS app format, or change one installed that way under the same name. */
export function appInstallCompose<T = InstalledApp>(given: { input: ComposeAppInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("appInstallCompose", "mutation appInstallCompose($input: ComposeAppInput!) { appInstallCompose(input: $input) { release kind title runAs frontPort appPort phase message updatedAt } }", given, options);
}

/** Take an app off the box. Its files stay, so installing it again finds them. */
export function appRemove<T = InstalledApp>(given: { input: AppRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("appRemove", "mutation appRemove($input: AppRemoveInput!) { appRemove(input: $input) { release kind title runAs frontPort appPort phase message updatedAt } }", given, options);
}
