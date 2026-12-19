/* The two ways a document leaves on paper, side by side in the header:
 * Print (the browser's dialog, print.ts) and Export PDF, laid out by the
 * box with notes at the foot of each page (pdf.ts). Slides print only. */

import type { EditorView } from "prosemirror-view";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { FilePdf, Printer } from "@keyline-icons/react";
import { exportPdf } from "./pdf";

/** The file a PDF is made of: its id, its name and the editor showing it. */
export type PdfSource = { id: string | number; name: string; view: EditorView | null };

export function PrintButtons({ onPrint, pdf }: { onPrint: () => void; pdf: PdfSource | null }) {
  const t = useT();
  const view = pdf?.view ?? null;
  return (
    <>
      <Tooltip>
        <TooltipTrigger render={<Button variant="ghost" size="icon-sm" aria-label={t("paper.print")} onClick={onPrint} data-action="print" />}>
          <KeylineIcon icon={Printer} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </TooltipTrigger>
        <TooltipContent side="bottom">{t("paper.print")}</TooltipContent>
      </Tooltip>
      {pdf !== null && (
        <Tooltip>
          <TooltipTrigger
            render={
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={t("paper.pdf")}
                disabled={view === null}
                onClick={() => view !== null && void exportPdf(pdf.id, pdf.name, view.state.doc, { making: t("paper.pdf.making"), failed: t("paper.pdf.failed") })}
                data-action="pdf"
              />
            }
          >
            <KeylineIcon icon={FilePdf} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </TooltipTrigger>
          <TooltipContent side="bottom">{t("paper.pdf")}</TooltipContent>
        </Tooltip>
      )}
    </>
  );
}
