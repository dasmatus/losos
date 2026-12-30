/* A cloud document and what its editor needs before it is drawn: whose it
 * is, the editor's code, and the renderer in WebAssembly. Native `.paper`,
 * `.slides`, `.tmplt` and Markdown open in LosOS editors; legacy formats are
 * imported into native LosOS Office. */
import { loadMdx } from "@/mdx/wasm";
import { loadNotes } from "@/notes/markdown";
import type { DocMeta } from "../collab/api";
import type { Entry } from "../api";
import { document, file } from "../questions";
import type { Question } from "../reading";
import { OfficeFailure, openOffice, type OpenResponse } from "./api";
import { isMarkdown } from "./markdown/new";
import { isPaper } from "./paper/new";

export type Opened =
  | { kind: "paper" | "markdown"; entry: Entry; meta: DocMeta }
  | { kind: "legacy"; info: OpenResponse | OfficeFailure };

export const paperEditor = () => import("./paper/editor");

const legacy = async (id: string): Promise<Opened> => ({
  kind: "legacy",
  info: await openOffice(id).catch((error: unknown) => (error instanceof OfficeFailure ? error : new OfficeFailure("other", "", String(error)))),
});

async function open(name: string): Promise<Opened> {
  const id = Number(name);
  if (!Number.isSafeInteger(id)) return legacy(name);
  // Asked together; a legacy document's refusal is no answer to anything.
  const [entry, meta] = await Promise.allSettled([file(id).ask(), document(id).ask()]);
  if (entry.status === "rejected") return legacy(name);
  const paper = isPaper(entry.value.name);
  if (!paper && !isMarkdown(entry.value.name)) return legacy(name);
  if (meta.status === "rejected") throw meta.reason;
  await (paper ? Promise.all([paperEditor(), loadMdx()]) : loadNotes());
  return { kind: paper ? "paper" : "markdown", entry: entry.value, meta: meta.value };
}

export const office = (id: string): Question<Opened> => ({ key: `cloud/office/${id}`, ask: () => open(id) });
