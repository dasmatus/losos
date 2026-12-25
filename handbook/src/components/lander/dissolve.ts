import {smooth, span} from './math';
import {cellSide, Side} from './order';

/** Which picture shows, and how far it has turned into the next one. */
export type Turn = {index: number; part: number};

/** Where a row of `count` pictures is at `at`, 0 to 1. Every picture rests before it turns. */
export function turnAt(at: number, count: number): Turn {
  const last = count - 1;
  const place = Math.min(last, at * (last + 0.6));
  const index = Math.floor(place);
  return {index, part: index === last ? 0 : span(place - index, 0.5, 1)};
}

/** How far the words beside the pictures have rolled, in words. */
export const rolledAt = ({index, part}: Turn): number => index + smooth(part);

/** A row of pictures on one canvas, each turning into the next a cell at a
 * time, left to right, through the two teals of the palette. */
export class Dissolve {
  readonly #cell = 50;
  get cell() { return this.#cell; }
  readonly #pen: CanvasRenderingContext2D;
  get pen() { return this.#pen; }
  readonly #pictures: HTMLImageElement[];
  #at = 0;

  readonly #canvas: HTMLCanvasElement;
  get canvas() { return this.#canvas; }
  constructor(
    canvas: HTMLCanvasElement,
    sources: string[],
  ) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext('2d')!;
    this.#pictures = sources.map((source) => {
      const picture = new Image();
      picture.onload = () => this.draw(this.#at);
      picture.src = source;
      return picture;
    });
  }

  draw(at: number): void {
    this.#at = at;
    const {index, part} = turnAt(at, this.#pictures.length);
    const {canvas, pen} = this;
    const now = this.#pictures[index];
    if (now.naturalWidth) pen.drawImage(now, 0, 0, canvas.width, canvas.height);
    if (part) this.drawNext(this.#pictures[index + 1], index, part);
  }

  drawNext(next: HTMLImageElement, index: number, part: number): void {
    if (!next.naturalWidth) return;
    const {canvas, cell, pen} = this;
    const [cols, rows] = [canvas.width / cell, canvas.height / cell];
    const scale = next.naturalWidth / canvas.width;
    for (let x = 0; x < cols; x++) {
      for (let y = 0; y < rows; y++) {
        const side = cellSide(x, y, x / cols, index, part);
        if (side === Side.Now) continue;
        if (side === Side.Next) {
          pen.drawImage(next, x * cell * scale, y * cell * scale, cell * scale, cell * scale, x * cell, y * cell, cell, cell);
          continue;
        }
        pen.fillStyle = side === Side.DeepTeal ? '#0e6e7d' : '#48b3c0';
        pen.fillRect(x * cell, y * cell, cell, cell);
      }
    }
  }

  rolled(): number {
    return rolledAt(turnAt(this.#at, this.#pictures.length));
  }
}
