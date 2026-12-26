/* Help with widgets, mini-apps and pages while they are written: the code
 * `losos lsp` links too (backend/code-help-core), built to WebAssembly.
 * ./pkg is gitignored: `bun run code-help` writes it in a checkout and the
 * Nix build copies the losos-code-help-wasm package into it. */

import { flawsIn, Loader, type Helper } from "@/components/editor/helper";
import init, { Blocks, Draft, Note } from "./pkg/losos_code_help_core.js";
import wasmUrl from "./pkg/losos_code_help_core_bg.wasm?url";

export const codeLoader = new Loader(() => init({ module_or_path: wasmUrl }));

/** A note or a page of a wiki, for its links and tags. */
export async function readNote(text: string, folder?: string): Promise<Note> {
  await codeLoader.load();
  return new Note(text, folder);
}

/** A Markdown file, for its code blocks. */
export const blockHelp = {
  load: () => codeLoader.load(),
  read: (text: string): Blocks | null => (codeLoader.loaded ? new Blocks(text) : null),
} satisfies Helper;

/** `format` is `html`, `css`, `javascript`, `jsx` or `mdx:` and a page. */
export function codeHelp(format: string, files: () => readonly string[]): Helper {
  const read = (text: string): Draft | null => (codeLoader.loaded ? new Draft(format, text, files().join("\n")) : null);
  return {
    load: () => codeLoader.load(),
    read,
    flaws: (text) => flawsIn(read(text)),
  };
}
