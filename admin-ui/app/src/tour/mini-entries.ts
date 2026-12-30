/* The entries the miniature's sidebar can draw: the name, the icon and the
 * depth of each, as the real sidebar has them. */

import type { MessageKey } from "@/lib/i18n";
import type { IconComponent } from "@/lib/icon";
import { paneById } from "@/screens/settings/panes";
import { Cloud, FileText, GitBranch, Grid2x2, HardDrive, Home, Message, Settings, Share } from "@keyline-icons/react";

/** The sidebar entries the miniature can draw, in the real sidebar's order. */
export type MiniEntry =
  | "overview"
  | "apps"
  | "documents"
  | "repos"
  | "cloud"
  | "storage"
  | "mesh"
  | "market"
  | "chat"
  | "settings"
  | "network"
  | "look"
  | "account"
  | "users"
  | "history"
  | "about"
  | "person";

export interface EntryLook {
  label: MessageKey;
  icon: IconComponent;
  /** Under the entry above it, as the real sidebar shows an open fold. */
  sub: boolean;
  /** It has entries of its own: an arrow at its end. */
  fold: boolean;
}

/** How each entry looks: its label, its icon and its depth. */
export function entryLook(id: MiniEntry): EntryLook {
  const row = (label: MessageKey, icon: IconComponent, fold = false): EntryLook => ({ label, icon, sub: false, fold });
  switch (id) {
    case "person":
    case "overview":
      return row("shell.nav.overview", Home);
    case "apps":
      return row("shell.nav.apps", Grid2x2, true);
    case "documents":
      return row("office.files.title", FileText);
    case "repos":
      return row("shell.nav.git", GitBranch, true);
    case "cloud":
      return row("shell.nav.cloud", Cloud, true);
    case "storage":
      return row("shell.nav.storage", HardDrive);
    case "mesh":
      return row("shell.nav.mesh", Share, true);
    case "chat":
      return row("shell.nav.chat", Message, true);
    case "settings":
      return row("shell.nav.settings", Settings, true);
    default:
      return { label: paneById(id).labelKey, icon: paneById(id).icon, sub: true, fold: false };
  }
}

/** The stretches of entries that sit under an open fold, by first and last index. */
export function foldRuns(entries: readonly MiniEntry[]): readonly { first: number; last: number }[] {
  const runs: { first: number; last: number }[] = [];
  entries.forEach((id, index) => {
    if (!entryLook(id).sub) return;
    const open = runs.at(-1);
    if (open !== undefined && open.last === index - 1) open.last = index;
    else runs.push({ first: index, last: index });
  });
  return runs;
}
