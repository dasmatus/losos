import {clamp} from './math';

/** The salmon, a photo drawn in thin upright strips: the further back a
 * strip, the more the beat of the tail squeezes and shifts it. */
export class Fish {
  readonly #pen: CanvasRenderingContext2D;
  get pen() { return this.#pen; }
  readonly #photo = new Image();
  get photo() { return this.#photo; }
  #swum = 0;
  get swum() { return this.#swum; }
  set swum(value: number) { this.#swum = value; }

  readonly #canvas: HTMLCanvasElement;
  get canvas() { return this.#canvas; }
  constructor(
    canvas: HTMLCanvasElement,
    source: string,
  ) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext('2d')!;
    this.#photo.onload = () => this.draw();
    this.#photo.src = source;
  }

  swim(speed: number): void {
    this.#swum += 0.09 + Math.min(0.28, speed * 0.012);
    this.draw();
  }

  draw(): void {
    const {canvas, pen, photo} = this;
    if (!photo.naturalWidth) return;
    const strip = 4;
    let right = 600;
    pen.clearRect(0, 0, canvas.width, canvas.height);
    for (let from = photo.width - strip; from >= 0; from -= strip) {
      const tail = clamp(1 - from / (photo.width * 0.72));
      const beat = Math.sin(this.#swum - tail * 2.6);
      const wide = strip * (1 - tail * 0.34 * Math.abs(beat));
      right -= wide;
      pen.drawImage(photo, from, 0, strip, photo.height, right, 66 + tail * beat * 13, wide + 0.8, photo.height);
    }
    // The still photo behind the canvas is for a browser without scripts.
    canvas.style.backgroundImage = 'none';
  }
}
