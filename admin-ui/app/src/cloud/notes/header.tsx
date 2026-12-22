import type * as React from "react";
import { Plus } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { PageTitle } from "@/repos/parts";
import { ViewHeader } from "../view-header";

/** The top of every Notes page, the head every place in Cloud has: the title, this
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
    <ViewHeader
      title={title}
      lead={
        <div className="flex min-w-0 flex-col gap-1">
          {above}
          <PageTitle className="truncate">
            <span data-note-title>{title}</span>
          </PageTitle>
        </div>
      }
    >
      {children}
      <Button size="sm" onClick={onNew} data-new-note>
        <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("notes.new")}
      </Button>
    </ViewHeader>
  );
}
