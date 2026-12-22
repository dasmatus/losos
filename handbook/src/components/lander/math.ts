export const clamp = (value: number, low = 0, high = 1): number => Math.min(high, Math.max(low, value));

/** How far `at` is through the stretch from `from` to `to`, 0 to 1. */
export const span = (at: number, from: number, to: number): number => clamp((at - from) / (to - from));

export const mix = (from: number, to: number, part: number): number => from + (to - from) * part;

export const smooth = (part: number): number => part * part * (3 - 2 * part);

/** A steady random number for a mosaic cell, 0 to 1. */
export function noise(x: number, y: number): number {
  const raw = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
  return raw - Math.floor(raw);
}
