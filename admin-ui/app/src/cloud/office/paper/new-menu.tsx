/* The Cloud toolbar's "New document": a blank document, or, from the
 * arrow beside it, one started from a template. The menu lists the
 * templates in the open folder and in the top-level Templates folder; a
 * pick goes to /cloud/office/new?template=<id> (from-template.tsx). */

import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { ChevronDown, FilePlus } from "@keyline-icons/react";
import { cloud, type Entry } from "../../api";
import { shownName } from "./new";

function templatesIn(entries: readonly Entry[]): Entry[] {
  return entries.filter((e) => !e.dir && /\.tmpltx?$/i.test(e.name));
}

export function NewDocument({ here, onBlank, disabled }: { here: readonly Entry[]; onBlank: () => void; disabled: boolean }) {
  const t = useT();
  const navigate = useNavigate();
  const [shared, setShared] = React.useState<Entry[]>([]);
  const onOpenChange = (open: boolean) => {
    if (!open) return;
    // Asked only when the folder is there, so a box without one logs no 404.
    cloud
      .list("")
      .then((top) => (top.entries.some((e) => e.dir && e.name === "Templates") ? cloud.list("Templates") : { entries: [] }))
      .then(
        (listed) => setShared(templatesIn(listed.entries)),
        () => setShared([]),
      );
  };
  const seen = new Set<number>();
  const templates = [...templatesIn(here), ...shared].filter((e) => !seen.has(e.id) && seen.add(e.id));
  return (
    <div className="flex items-center">
      <Button size="sm" variant="secondary" className="rounded-r-none" onClick={onBlank} disabled={disabled} data-new="paper">
        <KeylineIcon icon={FilePlus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        <span className="max-sm:sr-only">{t("office.md.newDoc")}</span>
      </Button>
      <DropdownMenu onOpenChange={onOpenChange}>
        <DropdownMenuTrigger
          render={<Button size="sm" variant="secondary" className="rounded-l-none border-l border-hair px-1.5" disabled={disabled} aria-label={t("paper.pickTemplate")} title={t("paper.pickTemplate")} data-new="from-template" />}
        >
          <KeylineIcon icon={ChevronDown} size={14} aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          {templates.length === 0 ? (
            <DropdownMenuItem disabled>{t("paper.noTemplates")}</DropdownMenuItem>
          ) : (
            templates.map((e) => (
              <DropdownMenuItem key={e.id} onClick={() => navigate(`/office/new?template=${e.id}`)} data-template={e.path}>
                {shownName(e.name)}
              </DropdownMenuItem>
            ))
          )}
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
