/* Export PDF: the box lays the document out with real pages
 * (backend/src/cloud/pdf/), footnotes at the foot of the page that cites
 * them and the table of contents with page numbers. The page sends the
 * text as it stands, so the PDF has the last keystroke even before the
 * box has written the file; pictures come from the file's folder or its
 * package. */

import type { Node as PMNode } from "prosemirror-model";
import { toast } from "@/components/ui/toast";
import { toMdx } from "@/mdx/to-mdx";
import { CLOUD_OFFICE_API } from "../api";

/** Asks the box for the PDF of `doc`, file `id`, and saves it as
 * `<name>.pdf`. Says so when it cannot. */
export async function exportPdf(id: string | number, name: string, doc: PMNode, words: { making: string; failed: string }): Promise<void> {
  const making = "paper-pdf";
  toast.status(words.making, undefined, { id: making, duration: 120_000 });
  try {
    const res = await fetch(`${CLOUD_OFFICE_API}/pdf/${encodeURIComponent(String(id))}`, {
      method: "POST",
      headers: { "Content-Type": "text/plain; charset=utf-8" },
      credentials: "same-origin",
      body: toMdx(doc),
    });
    if (!res.ok) throw new Error((await res.text()).slice(0, 400));
    const url = URL.createObjectURL(await res.blob());
    const a = document.createElement("a");
    a.href = url;
    a.download = `${name.replace(/\.[^.]+$/, "")}.pdf`;
    a.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
    toast.dismiss(making);
  } catch (e) {
    toast.error(words.failed, e instanceof Error ? e.message : undefined, { help: "index", settles: making });
  }
}
