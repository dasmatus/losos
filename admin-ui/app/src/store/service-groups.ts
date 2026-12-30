import type { MessageKey } from "@/lib/i18n";
import type { StoreItem } from "./types";

/* The services sorted by what they are for. The box puts a category on each
 * (nix/store-list/rules.json); the page without JavaScript has the same order
 * (backend/plugins/basic/src/store/groups.rs). */

type Category =
  | "media"
  | "files"
  | "reading"
  | "home"
  | "automation"
  | "monitoring"
  | "databases"
  | "programming"
  | "other";

function categories(): Category[] {
  return ["media", "files", "reading", "home", "automation", "monitoring", "databases", "programming", "other"];
}

export interface ServiceGroup {
  id: Category;
  labelKey: MessageKey;
  items: readonly StoreItem[];
}

/** The groups that have services. A category this page does not know is Other. */
export function serviceGroups(items: readonly StoreItem[]): ServiceGroup[] {
  const known = new Set<string>(categories());
  const categoryOf = (item: StoreItem): string => (known.has(item.category ?? "") ? (item.category ?? "") : "other");
  return categories()
    .map((id): ServiceGroup => ({
      id,
      labelKey: `storeServices.group.${id}`,
      items: items.filter((item) => categoryOf(item) === id),
    }))
    .filter((group) => group.items.length > 0);
}
