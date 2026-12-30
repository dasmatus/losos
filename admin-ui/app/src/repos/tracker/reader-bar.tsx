import type * as React from "react";
import { ArrowLeft, PanelRight } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";

/** The bar over an open issue. Beside the list the issue is a sidebar, which
 *  its button puts away; on a phone it covers the list, and an arrow goes back. */
export function ReaderBar({ issueKey, onBack, children }: { issueKey: string; onBack: () => void; children?: React.ReactNode }) {
  const t = useT();
  return (
    <div className="flex items-center gap-1.5 border-b border-hair px-3 py-2">
      <Button variant="ghost" size="icon-sm" onClick={onBack} aria-label={t("tracker.reader.back")} title={t("tracker.reader.back")}>
        <KeylineIcon icon={ArrowLeft} size={16} strokeWidth={1.5} color="currentColor" className="md:hidden" aria-hidden="true" />
        <KeylineIcon icon={PanelRight} size={16} strokeWidth={1.5} color="currentColor" className="max-md:hidden" aria-hidden="true" />
      </Button>
      <span className="min-w-0 flex-1 truncate font-mono text-[12.5px] text-muted">{issueKey}</span>
      {children}
    </div>
  );
}
