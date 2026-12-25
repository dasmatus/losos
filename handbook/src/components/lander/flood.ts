import {floodLate} from './order';

/** The teal cells that fill the screen from the water up, once the salmon is home. */
export class Flood {
  readonly #cell = 40;
  get cell() { return this.#cell; }
  readonly #pen: CanvasRenderingContext2D;
  get pen() { return this.#pen; }

  readonly #canvas: HTMLCanvasElement;
  get canvas() { return this.#canvas; }
  constructor(canvas: HTMLCanvasElement) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext('2d')!;
  }

  draw(filled: number, width: number, height: number): void {
    const {canvas, cell, pen} = this;
    const [cols, rows] = [Math.ceil(width / cell), Math.ceil(height / cell)];
    if (canvas.width !== cols) canvas.width = cols;
    if (canvas.height !== rows) canvas.height = rows;
    canvas.style.width = `${cols * cell}px`;
    canvas.style.height = `${rows * cell}px`;
    pen.clearRect(0, 0, cols, rows);
    if (!filled) return;
    pen.fillStyle = getComputedStyle(canvas).color;
    for (let x = 0; x < cols; x++) {
      for (let y = 0; y < rows; y++) {
        if (filled === 1 || floodLate(x, y, rows) < filled) pen.fillRect(x, y, 1, 1);
      }
    }
  }
}
