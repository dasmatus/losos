/* JSON Canvas colours: "1" to "6" are the presets (red, orange, yellow,
 * green, cyan, purple, as Obsidian draws them), anything else a hex colour.
 * The presets are house tokens in lab.css (--dg-c1 … --dg-c6), so they follow
 * the theme; a hex colour is the file's and stays as written. */

export class Colors {
  static readonly #presets = ["1", "2", "3", "4", "5", "6"] as const;
  static get presets() { return Colors.#presets; }
  static readonly #hex = /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/;
  static get hex() { return Colors.#hex; }
}
export type Preset = (typeof Colors.presets)[number];

export function isColor(c: string | undefined): c is string {
  return c !== undefined && ((Colors.presets as readonly string[]).includes(c) || Colors.hex.test(c));
}

/** The CSS value a card or an arrow of colour `c` draws with; none for no colour. */
export function colorValue(c: string | undefined): string | undefined {
  if (!isColor(c)) return undefined;
  return Colors.hex.test(c) ? c : `var(--dg-c${c})`;
}

