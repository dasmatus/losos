import {Arc, type Point} from './arc';
import {Fish} from './fish';
import {Logo, logoSize, middle} from './logo';
import {clamp, mix, smooth, span} from './math';

/** The salmon jumping back into the sidebar when the reader leaves for
 * another page. It starts where the salmon was last seen, or below the
 * window's edge. Its canvas hangs on the body, since the landing page can
 * be gone before it lands. */
export class Homing {
  readonly #logo = new Logo();
  get logo() { return this.#logo; }
  readonly #canvas = document.createElement('canvas');
  get canvas() { return this.#canvas; }
  readonly #fish: Fish;
  get fish() { return this.#fish; }
  readonly #flight = 850;
  readonly #from: Point;
  get from() { return this.#from; }
  /** Its size to begin with, less than 1 when caught on its way out. */
  readonly #grown: number = 1;
  get grown() { return this.#grown; }
  #age = 0;
  #last = 0;
  #landed?: () => void;

  constructor(photo: string, className: string) {
    const seen = this.find();
    const {canvas} = this;
    canvas.width = 640;
    canvas.height = 300;
    canvas.className = className;
    canvas.setAttribute('aria-hidden', 'true');
    canvas.toggleAttribute('data-homing', true);
    // The closing's picture is the bare photo, 521 of the canvas's 640 pixels.
    const wide = seen ? seen.offsetWidth * (seen.tagName === 'IMG' ? 640 / 521 : 1) : Math.min(420, innerWidth * 0.6);
    canvas.style.width = `${wide}px`;
    if (seen) {
      const {a, b} = new DOMMatrix(getComputedStyle(seen).transform);
      this.#grown = Math.hypot(a, b);
      // From here on this is the only one there is.
      seen.style.visibility = 'hidden';
    }
    this.#from = seen ? middle(seen) : {x: innerWidth * 0.6, y: innerHeight + 120};
    this.#fish = new Fish(canvas, photo);
  }

  /** The salmon the reader sees: in the river, in the air or at the end. */
  find(): HTMLElement | undefined {
    return [...document.querySelectorAll<HTMLElement>('[data-salmon]')].find((el) => {
      const box = el.getBoundingClientRect();
      const seen = box.width > 0 && box.bottom > 0 && box.top < innerHeight;
      return seen && getComputedStyle(el).visibility === 'visible';
    });
  }

  start(landed?: () => void): void {
    this.#landed = landed;
    document.body.append(this.#canvas);
    requestAnimationFrame((time) => this.frame(time));
  }

  frame(time: number): void {
    this.#age += Math.min(40, time - (this.#last || time));
    this.#last = time;
    const mark = this.#logo.inSidebar();
    if (!mark || this.#age >= this.#flight || !this.#logo.lively) {
      this.#logo.out = false;
      this.#canvas.remove();
      this.#landed?.();
      return;
    }
    this.fly(mark, clamp(this.#age / this.#flight));
    requestAnimationFrame((next) => this.frame(next));
  }

  /** The leap out of the sidebar run backwards, with the photo mirrored:
   * it heads left. At the logo it turns round to face right again. */
  fly(mark: HTMLElement, part: number): void {
    const {canvas, fish, from, grown, logo} = this;
    const spot = new Arc(middle(mark), from).at(1 - part);
    const round = smooth(span(part, 0.72, 1));
    const turn = mix(spot.turn, logo.tilt, round);
    const size = grown ** (1 - smooth(part)) * logoSize(mark, canvas) ** smooth(part);
    const side = -Math.cos(Math.PI * round);
    canvas.style.transform = `translate3d(${spot.x - canvas.offsetWidth / 2}px,${spot.y - canvas.offsetHeight / 2}px,0) rotate(${turn}rad) scale(${size * side},${size})`;
    fish.swim(14);
  }
}
