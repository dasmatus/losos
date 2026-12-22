import type * as React from "react";
import { Plus } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { PageTitle } from "@/repos/parts";

/** The top of every Notes page, as LosOS Repos has it: the title, this
 *  page's own controls, and New note at the right. */
export function NotesHeader({
  title,
  above,
  onNew,
  children,
}: {
  title: string;
  /** A line over the title: the folder a note is in. */
  above?: React.ReactNode;
  onNew: () => void;
  children?: React.ReactNode;
}) {
  const t = useT();
  return (
    <header className="flex min-h-9 flex-wrap items-center gap-3" data-notes-header>
      <div className="flex min-w-0 flex-col gap-1">
        {above}
        <PageTitle className="truncate">
          <span data-note-title>{title}</span>
        </PageTitle>
      </div>
      <div className="ml-auto flex flex-wrap items-center gap-2">
        {children}
        <Button size="sm" onClick={onNew} data-new-note>
          <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("notes.new")}
        </Button>
      </div>
    </header>
  );
}
