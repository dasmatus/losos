import type {Light} from './lights';

/** Where the camera is: its corner in the world, and how many CSS pixels a world unit takes. */
export type Camera = {x: number; y: number; unit: number};

/** A mosaic drawn at one canvas pixel a cell. The canvas moves with the
 * camera, so a cell stays where it is in the world. */
export class Mosaic {
  readonly #cell = 16;
  get cell() { return this.#cell; }
  readonly #pen: CanvasRenderingContext2D;

  readonly #canvas: HTMLCanvasElement;
  get canvas() { return this.#canvas; }
  readonly #light: Light;
  constructor(
    canvas: HTMLCanvasElement,
    light: Light,
  ) {
    this.#canvas = canvas;
    this.#light = light;
    this.#pen = canvas.getContext('2d')!;
  }

  draw(time: number, camera: Camera, width: number, height: number): void {
    const {canvas, cell} = this;
    const size = cell * camera.unit;
    const [cols, rows] = [Math.ceil(width / size) + 1, Math.ceil(height / size) + 1];
    const [left, top] = [Math.floor(camera.x / cell), Math.floor(camera.y / cell)];
    if (canvas.width !== cols) canvas.width = cols;
    if (canvas.height !== rows) canvas.height = rows;
    canvas.style.width = `${cols * size}px`;
    canvas.style.height = `${rows * size}px`;
    canvas.style.setProperty('--cell', `${size}px`);
    canvas.style.transform = `translate3d(${(left * cell - camera.x) * camera.unit}px,${(top * cell - camera.y) * camera.unit}px,0)`;
    this.#pen.putImageData(this.picture(time, left, top, cols, rows), 0, 0);
  }

  picture(time: number, left: number, top: number, cols: number, rows: number): ImageData {
    const picture = this.#pen.createImageData(cols, rows);
    for (let row = 0; row < rows; row++) {
      for (let col = 0; col < cols; col++) {
        const lit = this.#light(col + left, row + top, time, rows);
        if (!lit) continue;
        const [red, green, blue, alpha] = lit;
        picture.data.set([red, green, blue, alpha * 255], (row * cols + col) * 4);
      }
    }
    return picture;
  }
}
