/* What a page of Notes needs before it is drawn, besides the vault
 * (vault-store.ts). */
import { useKept } from "@/kept/use-kept";
import { loadNotes } from "@/notes/markdown";
import { joinPath } from "../api";
import type { Question } from "../reading";
import { readText } from "./api";

/** A note's text; null where no note is open. */
export function noteText(root: string, path: string | null): Question<string | null> {
  if (path === null) return { key: "cloud/note", ask: () => Promise.resolve(null) };
  const file = joinPath(root, path);
  return { key: `cloud/note/${file}`, ask: async () => (await readText(file, { quiet: true })).text };
}

/** Whether the renderer of notes, which is WebAssembly, could be loaded. */
export function useRenderer(): boolean {
  return useKept("cloud/notes/renderer", () => loadNotes().then(() => true, () => false)).value;
}
