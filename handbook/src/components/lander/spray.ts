type Drop = {x: number; y: number; speedX: number; speedY: number; age: number; floor: number};

/** The square drops thrown up where the salmon breaks the surface. */
export class Spray {
  readonly #pen: CanvasRenderingContext2D;
  get pen() { return this.#pen; }
  readonly #life = 80;
  get life() { return this.#life; }
  #drops: Drop[] = [];

  readonly #canvas: HTMLCanvasElement;
  get canvas() { return this.#canvas; }
  constructor(canvas: HTMLCanvasElement) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext('2d')!;
  }

  burst(x: number, y: number): void {
    for (let count = 0; count < 46; count++) {
      const turn = -Math.PI * (0.15 + 0.7 * Math.random());
      const push = 3 + Math.random() * 9;
      this.#drops.push({
        x: x + (Math.random() - 0.5) * 120,
        y,
        speedX: Math.cos(turn) * push,
        speedY: Math.sin(turn) * push * 1.3,
        age: 0,
        floor: y + 24,
      });
    }
  }

  step(): void {
    if (!this.#drops.length) return;
    const {canvas, pen, life} = this;
    if (canvas.width !== canvas.clientWidth) canvas.width = canvas.clientWidth;
    if (canvas.height !== canvas.clientHeight) canvas.height = canvas.clientHeight;
    pen.clearRect(0, 0, canvas.width, canvas.height);
    pen.fillStyle = getComputedStyle(canvas).color;
    this.#drops = this.#drops.filter((drop) => ++drop.age < life && (drop.speedY < 0 || drop.y < drop.floor));
    for (const drop of this.#drops) {
      drop.x += drop.speedX;
      drop.speedY += 0.42;
      drop.y += drop.speedY;
      const size = 14 * (1 - drop.age / life);
      pen.fillRect(drop.x, drop.y, size, size);
    }
  }
}
