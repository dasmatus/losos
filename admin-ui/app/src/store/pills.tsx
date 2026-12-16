/* The Apps page's category pills: the first few on a row that scrolls
 * sideways on a narrow screen, the rest under More. A view chosen from
 * More names itself on that button, so the page always says where it is.
 */

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import { STORE_PILL_VISIBLE, type StoreView, type StoreViewMeta } from "./views";

export function StorePills({
  views,
  view,
  disabled,
  onView,
}: {
  views: StoreViewMeta[];
  view: StoreView;
  disabled: boolean;
  onView: (next: string) => void;
}) {
  const t = useT();
  const visible = views.slice(0, STORE_PILL_VISIBLE);
  const overflow = views.slice(STORE_PILL_VISIBLE);
  const chosen = overflow.find((pill) => pill.id === view);
  return (
    <div className="flex min-w-0 items-center gap-2">
      <div className="min-w-0 overflow-x-auto">
        <ToggleGroup value={view} onValueChange={onView} aria-label={t("store.pills.label")} data-testid="store-pills" size="sm">
          {visible.map((pill) => (
            <ToggleGroupItem key={pill.id} value={pill.id} disabled={disabled} data-view={pill.id} data-category={pill.id}>
              {t(pill.labelKey)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      </div>
      {overflow.length > 0 && (
        <DropdownMenu>
          <DropdownMenuTrigger
            render={
              <Button
                size="sm"
                variant={chosen === undefined ? "ghost" : "secondary"}
                className="shrink-0"
                data-testid="store-pills-more"
                data-active={chosen !== undefined || undefined}
                aria-haspopup="menu"
              />
            }
          >
            {chosen === undefined ? t("store.pills.more") : t(chosen.labelKey)}
          </DropdownMenuTrigger>
          <DropdownMenuContent align="start">
            {overflow.map((pill) => (
              <DropdownMenuItem key={pill.id} onClick={() => onView(pill.id)} data-view={pill.id}>
                {t(pill.labelKey)}
              </DropdownMenuItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </div>
  );
}
