import type { MessageKey } from "@/lib/i18n";

/* Which group of the Features pane a feature is listed under, by the first
 * part of its option's name: "chat.federation.enable" goes with "chat". A
 * feature nobody has placed is listed under "More", so it can still be
 * switched, and tests/feature-groups.browser.ts fails until it is placed. */

/** The groups, in the order the pane lists them. */
enum FeatureGroup {
  Files = "files",
  Talk = "talk",
  Code = "code",
  Apps = "apps",
  Others = "others",
  Box = "box",
  Rest = "rest",
}

enum GroupOf {
  cloud = FeatureGroup.Files,
  office = FeatureGroup.Files,
  sheets = FeatureGroup.Files,
  lab = FeatureGroup.Files,
  search = FeatureGroup.Files,
  chat = FeatureGroup.Talk,
  superDuperSecureMessaging = FeatureGroup.Talk,
  calls = FeatureGroup.Talk,
  mail = FeatureGroup.Talk,
  forum = FeatureGroup.Talk,
  repos = FeatureGroup.Code,
  ci = FeatureGroup.Code,
  t3code = FeatureGroup.Code,
  apps = FeatureGroup.Apps,
  store = FeatureGroup.Apps,
  docker = FeatureGroup.Apps,
  edgeGateway = FeatureGroup.Others,
  hivemind = FeatureGroup.Others,
  autoprovision = FeatureGroup.Others,
  identity = FeatureGroup.Box,
  configRepo = FeatureGroup.Box,
  logReader = FeatureGroup.Box,
  report = FeatureGroup.Box,
  splash = FeatureGroup.Box,
  startupSound = FeatureGroup.Box,
}

export interface GroupedFeatures<Feature> {
  id: string;
  titleKey: MessageKey;
  features: Feature[];
}

function groupOf(name: string): string {
  const groups: Readonly<Record<string, string>> = GroupOf;
  return groups[name.split(".", 1)[0] ?? ""] ?? FeatureGroup.Rest;
}

/** The features under their groups, each group keeping their order. A group
 *  with nothing in it is left out. */
export function groupFeatures<Feature extends { option: { name: string } }>(
  features: readonly Feature[],
): GroupedFeatures<Feature>[] {
  return Object.values(FeatureGroup)
    .map((id) => ({
      id,
      titleKey: `panes.features.group.${id}` as MessageKey,
      features: features.filter(({ option }) => groupOf(option.name) === id),
    }))
    .filter((group) => group.features.length > 0);
}
