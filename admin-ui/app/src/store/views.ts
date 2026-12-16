/* Category views of the Apps page: sidebar sub-items, the pill row, and
 * the compact shelf all share this list so they cannot disagree.
 *
 * `view` is the `?view=` query on /apps. `all` is the default (no query).
 * System-scope views are hidden from anyone who is not an administrator.
 */

import type { MessageKey } from "@/lib/i18n";

export type StoreView =
  | "all"
  | "installed"
  | "mcp"
  | "services"
  | "automation"
  | "files"
  | "media"
  | "skills"
  | "templates"
  | "sharing";

export interface StoreViewMeta {
  id: StoreView;
  labelKey: MessageKey;
  /** Whole-box services; administrators only. */
  admin?: boolean;
  /** Service category this view filters to, when it is one of those. */
  serviceCategory?: string;
}

/** Sidebar and pill order. The first few pills stay visible; the rest go
 *  under More. */
export const STORE_VIEWS: readonly StoreViewMeta[] = [
  { id: "all", labelKey: "store.view.all" },
  { id: "installed", labelKey: "store.view.installed" },
  { id: "mcp", labelKey: "store.view.mcp" },
  { id: "services", labelKey: "store.view.services", admin: true },
  { id: "automation", labelKey: "store.view.automation", admin: true, serviceCategory: "automation" },
  { id: "files", labelKey: "store.view.files", admin: true, serviceCategory: "files" },
  { id: "media", labelKey: "store.view.media", admin: true, serviceCategory: "media" },
  { id: "skills", labelKey: "store.view.skills" },
  { id: "templates", labelKey: "store.view.templates" },
  { id: "sharing", labelKey: "store.view.sharing" },
];

/** How many pills sit on the row before More. */
export const STORE_PILL_VISIBLE = 5;

export function storeHref(view: StoreView): string {
  return view === "all" ? "/apps" : `/apps?view=${view}`;
}

export function parseStoreView(raw: string | null): StoreView {
  const found = STORE_VIEWS.find((view) => view.id === raw);
  return found?.id ?? "all";
}

export function storeViewsFor(admin: boolean): StoreViewMeta[] {
  return STORE_VIEWS.filter((view) => view.admin !== true || admin);
}
