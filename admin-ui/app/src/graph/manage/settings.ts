/* Made by scripts/graph.ts from edge/graph/graphql-manage/settings.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { SettingsDraft, SettingsDraftInput } from "./settings-types";

/** A settings file with these edge settings, for the owner to sign on their own computer. Nothing is written. */
export function settingsDraft<T = SettingsDraft>(given: { input: SettingsDraftInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("settingsDraft", "mutation settingsDraft($input: SettingsDraftInput!) { settingsDraft(input: $input) { settings } }", given, options);
}
