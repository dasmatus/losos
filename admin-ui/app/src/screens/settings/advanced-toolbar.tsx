import * as React from "react";

import { Input } from "@/components/ui/input";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";

/* What stands above the options: the search, how many it finds, and
 * whether they are shown as a list or as the text of overrides.nix. */

export type AdvancedView = "list" | "text";

export function AdvancedToolbar({
  search,
  onSearch,
  count,
  view,
  onView,
}: {
  search: string;
  onSearch: (search: string) => void;
  count: number;
  view: AdvancedView;
  onView: (view: AdvancedView) => void;
}) {
  const t = useT();
  const searchId = React.useId();
  return (
    <div className="mb-4 flex flex-wrap items-center gap-3">
      {view === "list" && (
        <>
          <label htmlFor={searchId} className="sr-only">
            {t("advanced.search.label")}
          </label>
          <Input
            id={searchId}
            type="search"
            value={search}
            placeholder={t("advanced.search.placeholder")}
            autoComplete="off"
            spellCheck={false}
            className="max-w-xs"
            onChange={(event) => onSearch(event.target.value)}
          />
          <span className="text-[12.5px] text-muted tabular-nums" data-testid="advanced-count">
            {t("advanced.search.count", { count })}
          </span>
        </>
      )}
      <ToggleGroup
        aria-label={t("advanced.view.label")}
        className="ml-auto"
        value={view}
        onValueChange={(next) => onView(next === "text" ? "text" : "list")}
      >
        <ToggleGroupItem value="list">{t("advanced.view.list")}</ToggleGroupItem>
        <ToggleGroupItem value="text">{t("advanced.view.text")}</ToggleGroupItem>
      </ToggleGroup>
    </div>
  );
}
