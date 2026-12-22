import {noise, smooth, span} from './math';

/** Which picture shows, and how far it has turned into the next one. */
export type Turn = {index: number; part: number};

/** A row of pictures on one canvas, each turning into the next a cell at a
 * time, left to right, through the two teals of the palette. */
export class Dissolve {
  readonly cell = 50;
  readonly pen: CanvasRenderingContext2D;
  readonly pictures: HTMLImageElement[];
  at = 0;

  constructor(
    readonly canvas: HTMLCanvasElement,
    sources: string[],
  ) {
    this.pen = canvas.getContext('2d')!;
    this.pictures = sources.map((source) => {
      const picture = new Image();
      picture.onload = () => this.draw(this.at);
      picture.src = source;
      return picture;
    });
  }

  /** Where the row is at `at`, 0 to 1. Every picture rests before it turns. */
  turn(at: number): Turn {
    const last = this.pictures.length - 1;
    const place = Math.min(last, at * (last + 0.6));
    const index = Math.floor(place);
    return {index, part: index === last ? 0 : span(place - index, 0.5, 1)};
  }

  draw(at: number): void {
    this.at = at;
    const {index, part} = this.turn(at);
    const {canvas, pen} = this;
    const now = this.pictures[index];
    if (now.naturalWidth) pen.drawImage(now, 0, 0, canvas.width, canvas.height);
    if (part) this.drawNext(this.pictures[index + 1], index, part);
  }

  drawNext(next: HTMLImageElement, index: number, part: number): void {
    if (!next.naturalWidth) return;
    const {canvas, cell, pen} = this;
    const [cols, rows] = [canvas.width / cell, canvas.height / cell];
    const scale = next.naturalWidth / canvas.width;
    for (let x = 0; x < cols; x++) {
      for (let y = 0; y < rows; y++) {
        const late = noise(x + index * 7, y) * 0.5 + (x / cols) * 0.36;
        const ripe = (part - late) / 0.14;
        if (ripe <= 0) continue;
        if (ripe >= 1) {
          pen.drawImage(next, x * cell * scale, y * cell * scale, cell * scale, cell * scale, x * cell, y * cell, cell, cell);
          continue;
        }
        pen.fillStyle = noise(y, x) > 0.4 ? '#0e6e7d' : '#48b3c0';
        pen.fillRect(x * cell, y * cell, cell, cell);
      }
    }
  }

  /** How far the words beside the pictures have rolled, in words. */
  rolled(): number {
    const {index, part} = this.turn(this.at);
    return index + smooth(part);
  }
}
