import type { Entry, FoldEntry, LinkEntry } from "@/components/app-sidebar";
import { paneManaged } from "@/lib/managed";
import { Lock } from "@keyline-icons/react";

/* The sidebar of a box that joined an edge gateway. The pages whose options
 * the gateway sets leave their usual places for one fold, "Managed by the
 * edge", above Settings. */

const isManaged = (entry: Entry): entry is LinkEntry =>
  entry.kind === "link" && entry.pane !== undefined && paneManaged(entry.pane);

/** `tree` with the managed pages moved into their fold. */
export function underGateway(tree: readonly Entry[]): readonly Entry[] {
  const moved: Entry[] = [];
  const rest: Entry[] = [];
  for (const entry of tree) {
    if (isManaged(entry)) {
      const { children, ...link } = entry;
      moved.push(link, ...(children ?? []));
    } else if (entry.kind === "fold") {
      moved.push(...entry.children.filter(isManaged));
      const children = entry.children.filter((child) => !isManaged(child));
      if (children.length > 0) rest.push({ ...entry, children });
    } else {
      rest.push(entry);
    }
  }
  if (moved.length === 0) return tree;
  const fold: FoldEntry = {
    kind: "fold",
    key: "managed",
    label: "managed.section",
    icon: Lock,
    railTo: "/mesh",
    children: moved,
  };
  const settings = rest.findIndex((entry) => entry.key === "settings");
  const at = settings === -1 ? rest.length : settings;
  return [...rest.slice(0, at), fold, ...rest.slice(at)];
}
