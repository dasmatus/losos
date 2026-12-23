/* The sidebar's entries where nothing folds: the flyouts of the icon rail,
 * and the menu bar of macOS in the LosOS app. */

import type { Entry, LinkEntry } from "@/components/app-sidebar";
import type { MenuPlace } from "@/lib/app-menus";
import type { IconComponent } from "@/lib/icon";
import type { useT } from "@/lib/i18n-react";
import type { StoreView } from "@/store/views";

/** An entry's own page, where its children do not list it, then theirs. */
export function railDestinations(
  entry: Entry,
  t: ReturnType<typeof useT>,
): { key: string; to: string; label: string; icon: IconComponent; view?: StoreView }[] {
  const children = (entry.children ?? []).filter((child): child is LinkEntry => child.kind === "link");
  const parentTo = entry.kind === "fold" ? entry.railTo : entry.to;
  const parentAlreadyListed = children.some((child) => child.to === parentTo);
  const parent = parentAlreadyListed
    ? []
    : [{ key: `${entry.key}-self`, to: parentTo, label: t(entry.label), icon: entry.icon }];
  return [
    ...parent,
    ...children.map((child) => ({
      key: child.key,
      to: child.to,
      label: t(child.label),
      icon: child.icon,
      view: child.view,
    })),
  ];
}

/** The whole sidebar as menus, one level deep. */
export function menuPlaces(tree: readonly Entry[], t: ReturnType<typeof useT>): MenuPlace[] {
  return tree.map((entry) => ({
    label: t(entry.label),
    to: entry.kind === "fold" ? entry.railTo : entry.to,
    children: (entry.children ?? []).length === 0 ? [] : railDestinations(entry, t).map(({ label, to }) => ({ label, to, children: [] })),
  }));
}
