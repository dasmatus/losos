/* The pixel field: a grid of square cells over the page's ground. A few
 * cells breathe on their own clock, and a wave-shaped band of cells drifts
 * slowly across the window. Every value is a smooth function of the time,
 * so nothing pops, and a still frame is just the field at one moment.
 *
 * Drawn on a canvas a third of the window's size, one cell to ten of its
 * pixels, and scaled up three times with `image-rendering: pixelated`:
 * 30 px cells on screen with a 6 px gap, for a ninth of the pixels a
 * full-size canvas would fill on every frame. No GPU is assumed. */

/** The field's numbers, in canvas pixels unless named otherwise. */
export enum Field {
  /** One cell on the canvas, gap included. */
  Cell = 10,
  /** The cell's inset on each side, leaving the gap between two cells. */
  Inset = 1,
  /** Canvas pixels to CSS pixels. */
  Scale = 3,
  /** Share of cells that breathe on their own. */
  Twinkle = 0.07,
  /** Above this a cell takes the brighter colour. */
  Bright = 0.42,
  /** The band's half-height, as a share of the window's height. */
  Spread = 0.16,
  /** Below this a cell is not drawn at all. */
  Floor = 0.02,
  /** Steps of strength a cell is drawn in: one fill each. */
  Steps = 24,
}

/** What the field draws with: the ground, its two cell colours, and how
 *  strong the cells may be (light grounds take them quieter). */
export interface Palette {
  ground: string;
  cell: string;
  bright: string;
  strength: number;
}

/** One cell's own numbers, fixed for the life of the grid. */
interface Seed {
  twinkles: boolean;
  phase: number;
  speed: number;
  share: number;
}

/** A small seeded generator (mulberry32), so a grid looks the same on every load. */
class Seeds {
  private state: number;

  constructor(seed: number) {
    this.state = seed >>> 0;
  }

  next(): number {
    this.state = (this.state + 0x6d2b79f5) >>> 0;
    let x = this.state;
    x = Math.imul(x ^ (x >>> 15), x | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  }
}

export class PixelFieldPainter {
  private cols = 0;
  private rows = 0;
  private seeds: Seed[] = [];

  /** Size the grid to a canvas of `width` by `height` canvas pixels. */
  resize(width: number, height: number): void {
    const cols = Math.ceil(width / Field.Cell);
    const rows = Math.ceil(height / Field.Cell);
    if (cols === this.cols && rows === this.rows) return;
    this.cols = cols;
    this.rows = rows;
    const random = new Seeds(cols * 7919 + rows);
    this.seeds = Array.from({ length: cols * rows }, () => ({
      twinkles: random.next() < Field.Twinkle,
      phase: random.next() * Math.PI * 2,
      speed: 0.72 + random.next() * 1.2,
      share: 0.35 + 0.65 * random.next(),
    }));
  }

  /** The band's centre line at column `i` and `seconds`, in canvas pixels:
   *  low in the window, waving, drifting to the right. */
  private centre(i: number, seconds: number): number {
    const height = this.rows * Field.Cell;
    const across = (i + 0.5) / this.cols;
    return (
      height * (0.62 + 0.06 * Math.sin(seconds * 0.05)) +
      height * 0.11 * Math.sin(across * Math.PI * 2.1 - seconds * 0.35) +
      height * 0.037 * Math.sin(across * Math.PI * 5.3 + seconds * 0.21)
    );
  }

  /** How lit the cell at column `i`, row `j` is, from 0 to 1, given its
   *  column's `centre` line at `seconds`. */
  private level(i: number, j: number, centre: number, seconds: number): number {
    const seed = this.seeds[j * this.cols + i];
    if (seed === undefined) return 0;
    const own = seed.twinkles ? 0.28 * Math.max(0, Math.sin(seconds * seed.speed + seed.phase)) ** 6 : 0;
    const distance = ((j + 0.5) * Field.Cell - centre) / (this.rows * Field.Cell * Field.Spread);
    const band = Math.exp(-distance * distance) * 0.85 * seed.share;
    return Math.min(1, own + 0.62 * band ** 1.4);
  }

  /** Every lit cell at `seconds`, as its column, row and level. */
  *cells(seconds: number): Generator<[number, number, number]> {
    for (let i = 0; i < this.cols; i++) {
      const centre = this.centre(i, seconds);
      for (let j = 0; j < this.rows; j++) {
        const value = this.level(i, j, centre, seconds);
        if (value >= Field.Floor) yield [i, j, value];
      }
    }
  }

  /** Draw the field at `seconds` onto `context`, ground first. Cells are
   *  gathered into one path per colour and step of strength, so a frame
   *  is a few dozen fills rather than one per cell. */
  paint(context: CanvasRenderingContext2D, palette: Palette, seconds: number): void {
    const size = Field.Cell - Field.Inset * 2;
    const paths = new Map<number, Path2D>();
    for (const [i, j, value] of this.cells(seconds)) {
      const key = Math.round(value * Field.Steps) * 2 + (value > Field.Bright ? 1 : 0);
      let path = paths.get(key);
      if (path === undefined) paths.set(key, (path = new Path2D()));
      path.rect(i * Field.Cell + Field.Inset, j * Field.Cell + Field.Inset, size, size);
    }
    context.globalAlpha = 1;
    context.fillStyle = palette.ground;
    context.fillRect(0, 0, context.canvas.width, context.canvas.height);
    for (const [key, path] of paths) {
      context.globalAlpha = (Math.floor(key / 2) / Field.Steps) * palette.strength;
      context.fillStyle = key % 2 === 1 ? palette.bright : palette.cell;
      context.fill(path);
    }
    context.globalAlpha = 1;
  }
}
