/* Help with settings, JSON files and shell commands while they are written:
 * the code `losos lsp` links too (backend/settings-help-core), built to
 * WebAssembly. ./pkg is gitignored: `bun run settings-help` writes it in a
 * checkout and the Nix build copies the losos-settings-help-wasm package
 * into it. */

import { Loader, type Helper, type HelperFlaw } from "@/components/editor/helper";
import type { OptionsResponse } from "@/lib/api";
import init, { Draft, Settings } from "./pkg/losos_settings_help_core.js";
import wasmUrl from "./pkg/losos_settings_help_core_bg.wasm?url";

const loader = new Loader(() => init({ module_or_path: wasmUrl }));

function helper(read: (text: string) => Draft): Helper {
  const draftOf = (text: string): Draft | null => (loader.loaded ? read(text) : null);
  return {
    load: () => loader.load(),
    read: draftOf,
    flaws(text) {
      const draft = draftOf(text);
      if (draft === null) return [];
      try {
        return JSON.parse(draft.flaws()) as HelperFlaw[];
      } finally {
        draft.free();
      }
    },
  };
}

export const jsonHelp = helper((text) => Draft.json(text));
export const shellHelp = helper((text) => Draft.shell(text));

/** The text of overrides.nix, held to the options of this box. */
export class NixSettings {
  readonly #help: Helper;
  #settings: Settings | null = null;

  constructor(options: OptionsResponse) {
    const read = (): Settings => (this.#settings ??= new Settings(JSON.stringify(options)));
    this.#help = helper((text) => read().read(text));
  }

  get help(): Helper {
    return this.#help;
  }

  /** Each option a text sets, by its name of today, as Nix writes it. */
  static assignments(text: string): ReadonlyMap<string, string> {
    return new Map(JSON.parse(Settings.assignments(text)) as [string, string][]);
  }
}
