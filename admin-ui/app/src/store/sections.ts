/* The store sections wired into the Apps pane (screens/settings/pane-apps.tsx),
 * in render order. Each section component lives in its own module and is
 * replaced by its owning worker; the metadata here stays.
 *
 * Scope, from the store's per-system / per-user split:
 *   system  administration of the whole box; administrators only.
 *   user    per-person; anyone who can open the Apps pane.
 * `section` is the backend/sections.json name passed to canUse(); a section
 * missing there is admin-only on the backend (enforcement lands later).
 */

import { canUse, type Me } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import type { StoreSectionMeta, StoreSectionScope } from "./types";

/** Backend section (backend/sections.json) the store sections live in. */
export const STORE_SECTION = "apps";

/** System-wide administration; administrators only. */
export const STORE_SYSTEM_SCOPE: StoreSectionScope = "system";
/** Per-person; not administrators-only. */
export const STORE_USER_SCOPE: StoreSectionScope = "user";

export const STORE_MCPS_SECTION: StoreSectionMeta = {
  id: "mcps",
  scope: STORE_USER_SCOPE,
  kind: "mcp",
  section: STORE_SECTION,
  titleKey: "storeMcps.title",
  testId: "store-mcps-section",
};

/* System scope: services from the external catalog added to this system. */
export const STORE_SERVICES_SECTION: StoreSectionMeta = {
  id: "services",
  scope: STORE_SYSTEM_SCOPE,
  kind: "service",
  section: STORE_SECTION,
  titleKey: "storeServices.title",
  testId: "store-services-section",
};

export const STORE_SKILLS_SECTION: StoreSectionMeta = {
  id: "skills",
  scope: STORE_USER_SCOPE,
  kind: "skill",
  section: STORE_SECTION,
  titleKey: "storeSkills.title",
  testId: "store-skills-section",
};

/* Tag/Assistant config sharing; user scope. Sharing itself supports both
 * private Git repos and signed links (StoreShareMode). */
export const STORE_SHARING_SECTION: StoreSectionMeta = {
  id: "sharing",
  scope: STORE_USER_SCOPE,
  kind: "config",
  section: STORE_SECTION,
  titleKey: "storeSharing.title",
  testId: "store-sharing-section",
};

/** All store sections, in render order. */
export const STORE_SECTIONS: readonly StoreSectionMeta[] = [
  STORE_MCPS_SECTION,
  STORE_SERVICES_SECTION,
  STORE_SKILLS_SECTION,
  STORE_SHARING_SECTION,
];

/* Whether `section` is visible to `me`, through the existing gating:
 * canUse(section.section) reads the backend's section rules (me.sections;
 * an administrator passes everything; anyone passes while /api/me has not
 * answered yet), and system scope additionally requires an administrator.
 * Disabled state inside a rendered section is separate (form.locked /
 * form.ready); this decides seeing and opening at all. */
export function canSeeStoreSection(section: StoreSectionMeta, me: Me | null): boolean {
  if (!canUse(section.section)) return false;
  if (section.scope === STORE_SYSTEM_SCOPE) return me !== null && me.admin === true;
  return true;
}

// ── Category/scope switcher (components/ui/toggle-group.tsx) ───────────────

/** i18n key for each scope's label (store.ts). */
export const STORE_SCOPE_LABEL_KEYS: Record<StoreSectionScope, MessageKey> = {
  system: "store.scope.system",
  user: "store.scope.user",
};

/** Whether `me` may pick the system scope at all. */
export function canSeeSystemScope(me: Me | null): boolean {
  return canSeeStoreSection(STORE_SERVICES_SECTION, me);
}

/* One ToggleGroupItem's worth: value + typed i18n label key. */
export interface StoreCategoryOption {
  value: string;
  labelKey: MessageKey;
  disabled?: boolean;
}

/** Scope options: System + User for administrators; user-only for anyone else. */
export function storeScopeOptions(me: Me | null): StoreCategoryOption[] {
  const options: StoreCategoryOption[] = [];
  if (canSeeSystemScope(me)) {
    options.push({ value: STORE_SYSTEM_SCOPE, labelKey: STORE_SCOPE_LABEL_KEYS.system });
  }
  options.push({ value: STORE_USER_SCOPE, labelKey: STORE_SCOPE_LABEL_KEYS.user });
  return options;
}

/** Top-level store categories: every section `me` can see, in render order. */
export function storeCategoryOptions(me: Me | null): StoreCategoryOption[] {
  return STORE_SECTIONS.filter((section) => canSeeStoreSection(section, me)).map((section) => ({
    value: section.id,
    labelKey: section.titleKey,
  }));
}
