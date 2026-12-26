import type { OptionsResponse, SettingsResponse } from "@/lib/api";
import { nixUnquote, OWNED, toLiteral } from "@/lib/option-value";
import type { NixSettings } from "@/lib/settings-help/language";
import type { SettingsForm } from "./use-settings-form";

interface Change {
  /** The options whose value the text changes. */
  names: string[];
  commit: () => void;
}

/** From the text of overrides.nix to the draft of the settings. */
export class SettingsText {
  /** Whether the box would take the text; no until the language is there. */
  static sound(nix: NixSettings, text: string): boolean {
    const draft = nix.help.read(text);
    draft?.free();
    return draft !== null && nix.help.flaws?.(text).length === 0;
  }

  /** What a text without mistakes changes. An option it no longer names
   *  goes back to its default. */
  static change(form: SettingsForm, options: OptionsResponse, set: ReadonlyMap<string, string>): Change {
    const steps = new Map<string, () => void>();
    for (const [name, { key }] of Object.entries(OWNED)) {
      const option = options.options.find((one) => one.name === name);
      const raw = set.get(name) ?? (option === undefined ? null : toLiteral(option.editor, option.default));
      const value = raw === null ? null : SettingsText.#value(raw);
      if (value !== null && value !== form.draft?.[key]) steps.set(name, () => form.set(key, value as SettingsResponse[typeof key]));
    }
    for (const name of new Set([...Object.keys(form.extra), ...set.keys()])) {
      const raw = set.get(name) ?? null;
      if (name in OWNED || raw === (form.extra[name] ?? null)) continue;
      steps.set(name, () => form.setExtra(name, raw));
    }
    return { names: [...steps.keys()], commit: () => steps.forEach((step) => step()) };
  }

  /** The settings the other panes own are on or off, or text. */
  static #value(raw: string): boolean | string | null {
    return raw === "true" ? true : raw === "false" ? false : nixUnquote(raw);
  }
}
