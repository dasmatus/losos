/* The store's shared category/scope switcher, built on the same ToggleGroup
 * primitive LosOS Git uses (components/ui/toggle-group.tsx): role=radiogroup
 * with one role=radio per item, aria-checked, roving tabindex, arrows to
 * move, aria-label from useT(). The four section workers reuse it for their
 * in-section category filters.
 *
 * Options: scope first (System + User for administrators; user-only for
 * anyone else), then any top-level store categories appended. Everything is
 * driven by store/sections.ts metadata and the store.scope.* labels in
 * i18n/store.ts. Labels are typed i18n keys with en/sk/de. A stable
 * data-view attribute on each item marks it for tests. No icons, so no
 * icon-aria concerns; nothing names a container runtime.
 */

import type { Me } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { StoreCategoryOption } from "./sections";
import { storeScopeOptions } from "./sections";

export type { StoreCategoryOption };

export interface StoreCategorySwitcherProps {
  /** Currently selected value. */
  value: string;
  onValueChange: (value: string) => void;
  /** Who is signed in; decides whether the system scope can be picked. */
  me: Me | null;
  /** Extra top-level store categories appended after scope; see
   *  storeCategoryOptions(). */
  categories?: readonly StoreCategoryOption[];
  variant?: "default" | "outline";
  size?: "default" | "sm" | "icon";
  /** Disable every item. */
  disabled?: boolean;
  /** aria-label message key; default store.categorySwitcher.label. */
  labelKey?: MessageKey;
  /** data-testid on the group. */
  testId?: string;
}

export function StoreCategorySwitcher({
  value,
  onValueChange,
  me,
  categories = [],
  variant = "default",
  size = "default",
  disabled = false,
  labelKey = "store.categorySwitcher.label",
  testId = "store-category-switcher",
}: StoreCategorySwitcherProps) {
  const t = useT();
  const options = [...storeScopeOptions(me), ...categories];
  return (
    <ToggleGroup
      variant={variant}
      size={size}
      value={value}
      onValueChange={onValueChange}
      aria-label={t(labelKey)}
      data-testid={testId}
      data-store-category-switcher
    >
      {options.map((option) => (
        <ToggleGroupItem
          key={option.value}
          value={option.value}
          disabled={disabled || option.disabled === true}
          data-view={option.value}
          data-category={option.value}
        >
          {t(option.labelKey)}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}
