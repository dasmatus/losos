/* Help with widgets, mini-apps, pages and YAML while they are written: the code
 * `losos lsp` links too (backend/code-help-core), built to WebAssembly.
 * ./pkg is gitignored: `bun run code-help` writes it in a checkout and the
 * Nix build copies the losos-code-help-wasm package into it. */

import { Loader, type Helper, type HelperFlaw, type Words } from "@/components/editor/helper";
import init, { Blocks, Draft, Note } from "./pkg/losos_code_help_core.js";
import wasmUrl from "./pkg/losos_code_help_core_bg.wasm?url";

const loader = new Loader(() => init({ module_or_path: wasmUrl }));

/** YAML's keys have dashes in them, and its values start after `: ` or `- `.
 *  A space alone indents, which asks for nothing. */
const yaml: Words = {
  opens: /[\p{L}_#][\p{L}\d_/@-]*|[:-] |\{\{ |[.['"]/u,
  goesOn: /^[\p{L}\d_/@#-]*$/u,
};

/** A note or a page of a wiki, for its links and tags. */
export async function readNote(text: string, folder?: string): Promise<Note> {
  await loader.load();
  return new Note(text, folder);
}

/** A Markdown file, for its code blocks. */
export const blockHelp = {
  load: () => loader.load(),
  read: (text: string): Blocks | null => (loader.loaded ? new Blocks(text) : null),
} satisfies Helper;

/** `format` is `html`, `css`, `javascript`, `jsx`, `mdx:` and a page or
 *  `yaml:` and a file's name. */
export function codeHelp(format: string, files: () => readonly string[]): Helper {
  const read = (text: string): Draft | null => (loader.loaded ? new Draft(format, text, files().join("\n")) : null);
  return {
    load: () => loader.load(),
    ...(format.startsWith("yaml:") ? { words: yaml } : {}),
    read,
    flaws(text) {
      const draft = read(text);
      if (draft === null) return [];
      try {
        return JSON.parse(draft.flaws()) as HelperFlaw[];
      } finally {
        draft.free();
      }
    },
  };
}
