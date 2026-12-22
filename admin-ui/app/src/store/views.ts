/* The pages of the Store. The sidebar lists them under Store and page.tsx
 * draws them, both from this list, so they cannot disagree.
 *
 * `view` is the `?view=` query on /apps; `all` is the Store's own page and
 * takes no query. The services are for the whole box, so only an
 * administrator sees them. */

import type { MessageKey } from "@/lib/i18n";
import type { IconComponent } from "@/lib/icon";
import { CircleCheck, FileText, Folder, Grid2x2, Image, Puzzle, Server, Share, StickyNote, Workflow } from "@keyline-icons/react";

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
  icon: IconComponent;
  /** Whole-box services; administrators only. */
  admin?: boolean;
  /** The one category of services this page shows. */
  serviceCategory?: string;
}

/** Every page, in the sidebar's order. */
export function storeViews(): StoreViewMeta[] {
  return [
    { id: "all", labelKey: "shell.nav.apps", icon: Grid2x2 },
    { id: "installed", labelKey: "store.view.installed", icon: CircleCheck },
    { id: "mcp", labelKey: "store.view.mcp", icon: Puzzle },
    { id: "services", labelKey: "store.view.services", icon: Server, admin: true },
    { id: "automation", labelKey: "store.view.automation", icon: Workflow, admin: true, serviceCategory: "automation" },
    { id: "files", labelKey: "store.view.files", icon: Folder, admin: true, serviceCategory: "files" },
    { id: "media", labelKey: "store.view.media", icon: Image, admin: true, serviceCategory: "media" },
    { id: "skills", labelKey: "store.view.skills", icon: StickyNote },
    { id: "templates", labelKey: "store.view.templates", icon: FileText },
    { id: "sharing", labelKey: "store.view.sharing", icon: Share },
  ];
}

export function storeHref(view: StoreView): string {
  return view === "all" ? "/apps" : `/apps?view=${view}`;
}

export function parseStoreView(raw: string | null): StoreView {
  return storeViews().find((view) => view.id === raw)?.id ?? "all";
}

export function storeViewsFor(admin: boolean): StoreViewMeta[] {
  return storeViews().filter((view) => view.admin !== true || admin);
}
