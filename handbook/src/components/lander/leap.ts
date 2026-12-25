import type {Point} from './arc';
import {Dive} from './dive';
import {Fish} from './fish';
import {Logo, logoSize, middle} from './logo';
import {clamp, mix, smooth} from './math';
import type {RiverScene} from './river-scene';

/** The salmon in the logo jumps out of the sidebar and dives into the
 * river, where the scene's own salmon swims on. It happens once, when the
 * page opens at its top; further down the salmon is out already. */
export class Leap {
  readonly #logo = new Logo();
  get logo() { return this.#logo; }
  readonly #fish: Fish;
  readonly #wait = 700;
  readonly #air = 950;
  readonly #swim = 750;
  #from?: Point;
  #small = 1;
  #age = 0;
  #last = 0;
  #queued = 0;
  #wet = false;

  readonly #scene: RiverScene;
  get scene() { return this.#scene; }
  readonly #flyer: HTMLCanvasElement;
  get flyer() { return this.#flyer; }
  constructor(
    scene: RiverScene,
    flyer: HTMLCanvasElement,
    photo: string,
  ) {
    this.#scene = scene;
    this.#flyer = flyer;
    this.#fish = new Fish(flyer, photo);
  }

  start(): () => void {
    if (this.#logo.lively) this.#queued = requestAnimationFrame((time) => this.frame(time));
    else this.land();
    return () => cancelAnimationFrame(this.#queued);
  }

  /** Whether the page has left its opening. */
  gone(): boolean {
    const {section, picture} = this.#scene.stage;
    return section.getBoundingClientRect().top < -picture.clientHeight * 0.7;
  }

  frame(time: number): void {
    const homing = document.querySelector('[data-homing]');
    if (homing && this.#from) return;
    // One still on its way back from an earlier visit gets home first.
    if (!homing && this.#fish.photo.complete) this.#age += Math.min(40, time - (this.#last || time));
    this.#last = time;
    if (this.gone() || this.#age >= this.#wait + this.#air + this.#swim) return this.land();
    if (this.#age >= this.#wait) this.fly(this.#age - this.#wait);
    this.#queued = requestAnimationFrame((next) => this.frame(next));
  }

  takeOff(): Point {
    const {flyer, logo, scene} = this;
    const mark = logo.inSidebar() ?? logo.overTitle();
    flyer.style.width = `${scene.fish.canvas.offsetWidth}px`;
    flyer.toggleAttribute('data-flying', true);
    if (mark) this.#small = logoSize(mark, flyer);
    logo.out = true;
    return mark ? middle(mark) : {x: 0, y: 0};
  }

  fly(age: number): void {
    this.#from ??= this.takeOff();
    const {offsetWidth, offsetHeight, style} = this.#flyer;
    const dive = new Dive(this.#from, middle(this.#scene.fish.canvas), this.surface(), offsetWidth);
    const inAir = clamp(age / this.#air);
    const under = clamp((age - this.#air) / this.#swim);
    const spot = under ? dive.water(under) : dive.air.at(inAir);
    const turn = under
      ? mix(spot.turn, this.#scene.turn, under)
      : mix(this.#logo.tilt, spot.turn, smooth(clamp(inAir * 3)));
    const size = this.#small ** (1 - smooth(inAir));
    const nose = spot.y + Math.sin(turn) * offsetWidth * size * 0.4;
    if (nose > this.surface() && !this.#wet) this.splash(spot.x + Math.cos(turn) * offsetWidth * size * 0.4);
    style.transform = `translate3d(${spot.x - offsetWidth / 2}px,${spot.y - offsetHeight / 2}px,0) rotate(${turn}rad) scale(${size})`;
    this.#fish.swim(under ? 6 * (1 - under) : 14);
  }

  surface(): number {
    const {camera, stage} = this.#scene;
    return stage.picture.getBoundingClientRect().top + (800 - camera.y) * camera.unit;
  }

  splash(x: number): void {
    const {spray, stage} = this.#scene;
    const box = stage.picture.getBoundingClientRect();
    this.#wet = true;
    spray.burst(x - box.left, this.surface() - box.top);
  }

  /** Hands over to the river's salmon. The sidebar's place stays empty; the
   * logo over a phone's title comes back, or its line would look broken. */
  land(): void {
    const {logo, scene} = this;
    scene.fish.swum = this.#fish.swum;
    scene.fish.draw();
    scene.stage.section.toggleAttribute('data-landed', true);
    this.#flyer.toggleAttribute('data-flying', false);
    logo.out = logo.lively && logo.inSidebar() !== undefined;
    if (this.#from) logo.overTitle()?.animate([{opacity: 0}, {opacity: 1}], 500);
  }
}
