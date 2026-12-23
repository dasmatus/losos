import {bandLight, crestLight, waterLight, type Light, type Pace, type Rgba} from '../../components/lander/lights';
import {noise} from '../../components/lander/math';
import {cellSide, Side} from '../../components/lander/order';
import {Png} from './png';

/** The part of a mosaic a picture holds, in cells of the river's world. */
type Piece = {light: Light; left: number; top: number; wide: number; high: number; lasts: number; frames: number};

/** The waves, a little faster or slower than live, so that each comes round
 * a whole number of times before a picture starts again. */
const round = (lasts: number, times: Pace): Pace =>
  Object.fromEntries(Object.entries(times).map(([wave, count]) => [wave, lasts / (count * 2 * Math.PI)])) as Pace;

const pieces: Record<string, Piece> = {
  water: {light: waterLight, left: -50, top: 28, wide: 440, high: 48, lasts: 25760, frames: 103},
  crest: {light: crestLight, left: -50, top: 28, wide: 440, high: 26, lasts: 12330, frames: 137},
  band: {light: bandLight, left: 0, top: 0, wide: 240, high: 44, lasts: 25760, frames: 103},
};

function film({light, left, top, wide, high, lasts, frames}: Piece, shown = frames): Uint8Array {
  const pace = round(lasts, {beat: 5, swellLeft: 2, swellRight: 1, crestLeft: 3, crestRight: 2});
  const colours: Rgba[] = [[0, 0, 0, 0]];
  const known = new Map<string, number>();
  const colourOf = (lit: Rgba): number => {
    const alpha = Math.min(15, Math.round(lit[3] * 15));
    if (!alpha) return 0;
    const name = `${lit.slice(0, 3)} ${alpha}`;
    if (!known.has(name)) known.set(name, colours.push([lit[0], lit[1], lit[2], alpha / 15]) - 1);
    return known.get(name)!;
  };
  const shot = (frame: number): Uint8Array =>
    Uint8Array.from({length: wide * high}, (_, index) => {
      const lit = light((index % wide) + left, Math.floor(index / wide) + top, (frame * lasts) / frames, high, pace);
      return lit ? colourOf(lit) : 0;
    });
  const shots = Array.from({length: shown}, (_, frame) => shot(frame));
  return new Png(colours).write({wide, high, frames: shots}, lasts / frames);
}

/** The cells that fill at one level of the flood's noise, 1 of `levels`. */
function flood(level: number, levels: number): Uint8Array {
  const [wide, high] = [64, 54];
  const cells = Uint8Array.from({length: wide * high}, (_, index) => {
    const [x, y] = [index % wide, Math.floor(index / wide)];
    return Math.floor(noise(x + 3, y + 9) * levels) === level ? 1 : 0;
  });
  return new Png([[0, 0, 0, 0], [72, 179, 192, 1]]).write({wide, high, frames: [cells]});
}

/** A screen turning into the next one, a step of it under the other. With
 * `teal`, the cells on their way; else those that show the next screen. */
function turn(index: number, steps: number, teal: boolean): Uint8Array {
  const [wide, high] = [32, 23];
  const cells = Uint8Array.from({length: wide * high * steps}, (_, cell) => {
    const [x, y] = [cell % wide, Math.floor(cell / wide) % high];
    const step = Math.floor(cell / (wide * high));
    const side = cellSide(x, y, x / wide, index, step / (steps - 1));
    if (teal) return side === Side.Teal ? 1 : side === Side.DeepTeal ? 2 : 0;
    return side === Side.Next ? 1 : 0;
  });
  const colours: Rgba[] = [[0, 0, 0, 0], [72, 179, 192, 1], [14, 110, 125, 1]];
  return new Png(teal ? colours : colours.slice(0, 2)).write({wide, high: high * steps, frames: [cells]});
}

export enum Count {
  FloodLevels = 20,
  TurnSteps = 40,
  Turns = 6,
}

/** Every picture the stylesheets name, by file name. Without scripts these
 * stand in for what the landers' canvases draw. */
export function pictures(): Map<string, Uint8Array> {
  const all = new Map<string, Uint8Array>();
  for (const [name, piece] of Object.entries(pieces)) {
    all.set(`${name}.png`, film(piece));
    all.set(`${name}-still.png`, film(piece, 1));
  }
  for (let level = 0; level < Count.FloodLevels; level++) all.set(`flood-${level}.png`, flood(level, Count.FloodLevels));
  for (let index = 0; index < Count.Turns; index++) {
    all.set(`turn-${index}.png`, turn(index, Count.TurnSteps, false));
    all.set(`teal-${index}.png`, turn(index, Count.TurnSteps, true));
  }
  return all;
}
