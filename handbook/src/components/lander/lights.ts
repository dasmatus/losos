import {clamp, noise} from './math';

export type Rgba = [red: number, green: number, blue: number, alpha: number];

/** What a mosaic cell shows, from its place in the world (counted in cells),
 * the time and the number of rows drawn. Null leaves it empty. */
export type Light = (x: number, y: number, time: number, rows: number, pace?: Pace) => Rgba | null;

/** How slow each of the waves is, in milliseconds a radian. */
export type Pace = {beat: number; swellLeft: number; swellRight: number; crestLeft: number; crestRight: number};

const lively: Pace = {beat: 900, swellLeft: 2600, swellRight: 4100, crestLeft: 620, crestRight: 980};

// The dark palette's --accent, which reads on both waters.
const teal = (alpha: number): Rgba | null => (alpha < 0.03 ? null : [72, 179, 192, alpha]);
const white = (alpha: number): Rgba => [236, 250, 251, alpha];

/** The row the surface is on: the sea, then the lake above the fall. */
const surface = (x: number): number => (x < 240 ? 50 : 29);

const beatOf = (grain: number, time: number, pace: Pace): number =>
  0.6 + 0.4 * Math.sin(time / pace.beat + grain * 40);

/** The slow swell the lit bands follow. */
const swell = (x: number, time: number, pace: Pace): number =>
  Math.sin(x * 0.13 + time / pace.swellLeft) * 0.55 + Math.sin(x * 0.05 - time / pace.swellRight) * 0.45;

/** Under water: a lit edge, a rolling band and stray cells. */
export const waterLight: Light = (x, y, time, _rows, pace = lively) => {
  const depth = y - surface(x);
  if (depth < 0) return null;
  const grain = noise(x, y);
  const beat = beatOf(grain, time, pace);
  const band = clamp(1 - Math.abs(depth - 11 - swell(x, time, pace) * 7) / 6) * 0.75;
  const near = Math.max(clamp(1 - depth / 6), band);
  return teal(near * (0.1 + grain * 0.62) * beat + (grain > 0.985 ? 0.5 * beat : 0));
};

/** The foam at the foot of the fall: middle and size of each puff. */
const puffs = [
  [234, 51, 1.6],
  [237, 50, 2.6],
  [240, 49, 3.2],
  [243, 50, 3.4],
  [246, 50, 2.2],
];

function fallLight(x: number, y: number, time: number): Rgba | null {
  if (x <= 230 || x >= 250) return null;
  const boil = noise(x, y + Math.floor(time / 130));
  if (puffs.some(([midX, midY, size]) => Math.hypot(x - midX, y - midY) < size + boil * 1.1 - 0.5)) {
    return white(0.78 + boil * 0.22);
  }
  if (x < 239 || x > 244 || y < 29 || y > 50) return null;
  const stream = noise(x, y - Math.floor(time / 70));
  return stream > 0.62 ? white(0.96) : [142, 208, 216, 0.72 + stream * 0.4];
}

/** In front of the salmon: the crest of the water and the waterfall. */
export const crestLight: Light = (x, y, time, _rows, pace = lively) => {
  const falling = fallLight(x, y, time);
  if (falling) return falling;
  const rise = y - surface(x);
  if (rise > 0 || rise < -1) return null;
  const wave = Math.sin(x * 0.42 + time / pace.crestLeft) + Math.sin(x * 0.17 - time / pace.crestRight);
  if (rise === 0) return white(wave > -0.4 ? 0.95 : 0.6);
  return wave > 0.9 ? white(0.9) : null;
};

/** The band behind the closing words. */
export const bandLight: Light = (x, y, time, rows, pace = lively) => {
  const grain = noise(x, y);
  const beat = beatOf(grain, time, pace);
  const middle = rows * (0.5 + swell(x, time, pace) * 0.18);
  const near = clamp(1 - Math.abs(y - middle) / (rows * 0.2));
  return teal(near * (0.1 + grain * 0.4) * beat + (grain > 0.985 ? 0.5 * beat : 0));
};
