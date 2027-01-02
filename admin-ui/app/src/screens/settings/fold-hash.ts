import type { SettingsPaneId } from "./panes";

/* Where a link from the Advanced pane lands on the pane that has the
 * option: the fold named by the link's hash opens (folds.tsx, and
 * src/store/landing-page.tsx for the Apps pane). */

/** The DOM id of a feature's switch. Dots are out, since querySelector would
 *  read them as class separators. */
export function featureSwitchId(name: string): string {
  return `feature-${name.replace(/\.enable$/, "").replace(/[.]/g, "-")}`;
}

/** The hash that opens the option's fold. No pane means the Features pane. */
export function foldHash(name: string, pane: SettingsPaneId | undefined): string | undefined {
  if (pane === undefined) return featureSwitchId(name);
  if (pane !== "apps") return undefined;
  if (name.startsWith("cloud.")) return "cloud";
  if (name.startsWith("repos.")) return "repos";
  return undefined;
}
