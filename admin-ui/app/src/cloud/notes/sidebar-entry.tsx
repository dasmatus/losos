import * as React from "react";
import { Chevron, Glyph } from "@/components/sidebar-glyph";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { SidebarMenuAction, SidebarMenuSubButton, SidebarMenuSubItem } from "@/components/ui/sidebar";
import { useT } from "@/lib/i18n-react";
import type { IconComponent } from "@/lib/icon";
import { useSiteLink } from "@/lib/site";
import { cn } from "@/lib/utils";

const SidebarNotes = React.lazy(() => import("./sidebar-notes"));

/** Notes under Cloud in the sidebar: the name opens the list, the chevron
 *  unfolds the vault. It unfolds by itself on the Notes page. */
export function NotesEntry({
  to,
  label,
  icon,
  here,
  pathname,
  search,
}: {
  to: string;
  label: string;
  icon: IconComponent;
  /** Whether Notes is the page on screen. */
  here: boolean;
  pathname: string;
  search: string;
}) {
  const t = useT();
  const link = useSiteLink();
  const [open, setOpen] = React.useState(here);
  React.useEffect(() => {
    if (here) setOpen(true);
  }, [here]);
  const params = new URLSearchParams(search);
  // A note, a tag or the graph is marked on its own row.
  const active = here && !params.has("note") && !params.has("tag") && params.get("view") !== "graph";
  return (
    <SidebarMenuSubItem data-notes-fold>
      <Collapsible open={open} onOpenChange={(next) => setOpen(next)}>
        <SidebarMenuSubButton isActive={active} className="pr-8" render={link(to, { "aria-current": active ? "page" : undefined })}>
          <Glyph icon={icon} active={active} />
          <span className="truncate">{label}</span>
        </SidebarMenuSubButton>
        <CollapsibleTrigger
          render={
            <SidebarMenuAction
              aria-label={t("shell.nav.subEntries", { name: label })}
              className={cn("top-0.5", active && "text-surface hover:bg-accent-wash hover:text-accent")}
            />
          }
        >
          <Chevron />
        </CollapsibleTrigger>
        <CollapsibleContent>
          <React.Suspense fallback={null}>
            <SidebarNotes pathname={pathname} search={search} here={here} />
          </React.Suspense>
        </CollapsibleContent>
      </Collapsible>
    </SidebarMenuSubItem>
  );
}
