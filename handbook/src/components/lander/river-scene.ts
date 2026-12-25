import {Fish} from './fish';
import {Flood} from './flood';
import {crestLight, waterLight} from './lights';
import {mix} from './math';
import {Mosaic, type Camera} from './mosaic';
import {follow, Track, whileSeen} from './scroll';
import {Spray} from './spray';
import {backAt, climbAt, floodAt, heights, storyAt} from './story';
import {Axis, lean, place} from './way';

/** The elements the scene moves. */
export type Stage = Record<'section' | 'picture' | 'fish' | 'water' | 'crest' | 'spray' | 'flood', HTMLElement>;

/** Moves the river with the page: the camera, the salmon, the water, the
 * captions and the flood at the end. The layers behind read the camera from
 * the section's custom properties (river.module.css). */
export class RiverScene {
  readonly #fish: Fish;
  get fish() { return this.#fish; }
  readonly #water: Mosaic;
  readonly #crest: Mosaic;
  readonly #spray: Spray;
  get spray() { return this.#spray; }
  readonly #flood: Flood;
  readonly #captions: HTMLElement[];
  #camera: Camera = {x: 0, y: 0, unit: 1};
  get camera() { return this.#camera; }
  #salmonX = 0;
  #turn = 0;
  get turn() { return this.#turn; }
  #speed = 0;
  #under = true;
  #painted = 0;

  readonly #stage: Stage;
  get stage() { return this.#stage; }
  constructor(
    stage: Stage,
    photo: string,
  ) {
    this.#stage = stage;
    const canvas = (name: keyof Stage): HTMLCanvasElement => stage[name] as HTMLCanvasElement;
    this.#fish = new Fish(canvas('fish'), photo);
    this.#water = new Mosaic(canvas('water'), waterLight);
    this.#crest = new Mosaic(canvas('crest'), crestLight);
    this.#spray = new Spray(canvas('spray'));
    this.#flood = new Flood(canvas('flood'));
    this.#captions = [...stage.section.querySelectorAll<HTMLElement>('[data-caption]')];
  }

  start(): () => void {
    const stops = [
      follow(this.#stage.section, Track.Pinned, 0, (at) => this.scrollTo(at)),
      whileSeen(this.#stage.picture, (time) => this.tick(time)),
    ];
    return () => stops.forEach((stop) => stop());
  }

  scrollTo(at: number): void {
    const {section, picture} = this.#stage;
    const story = storyAt(at);
    section.style.setProperty('--p', story.toFixed(5));
    this.showCaptions(story);
    this.moveCamera(story);
    this.moveSalmon(story);
    this.paint(performance.now());
    this.#flood.draw(floodAt(at), picture.clientWidth, picture.clientHeight);
  }

  /** A caption outside its stretch is hidden for real, so Tab never lands in it. */
  showCaptions(story: number): void {
    for (const caption of this.#captions) {
      const [from, to] = [Number(caption.dataset.from), Number(caption.dataset.to)];
      caption.toggleAttribute('data-on', story > from && story < to + 0.04);
    }
  }

  moveCamera(story: number): void {
    const {section, picture} = this.#stage;
    const unit = picture.clientHeight / 900;
    const wide = picture.clientWidth / unit;
    const middling = wide > 600 && wide <= 1000;
    const anchor = wide > 1000 ? 0.64 : 0.56;
    const back = middling ? backAt(story) : 0;
    const lake = wide > 700 ? heights.wideLake : heights.tallLake;
    this.#camera = {
      x: place(story, Axis.X) - wide * anchor - back,
      y: mix(heights.sea, lake, climbAt(story)),
      unit,
    };
    section.style.setProperty('--camera-x', `${(this.#camera.x * unit).toFixed(1)}px`);
    section.style.setProperty('--camera-y', `${(this.#camera.y * unit).toFixed(1)}px`);
  }

  moveSalmon(story: number): void {
    const {canvas} = this.#fish;
    const {x: left, y: top, unit} = this.#camera;
    const [x, y] = [place(story, Axis.X), place(story, Axis.Y)];
    const across = (x - left) * unit;
    this.#turn = lean(story) * 0.8;
    canvas.style.transform = `translate3d(${across - canvas.offsetWidth * 0.55}px,${(y - top) * unit - canvas.offsetHeight / 2}px,0) rotate(${this.#turn}rad)`;
    this.#speed = Math.abs(x - this.#salmonX);
    this.#salmonX = x;
    const atSea = x < 3860;
    const under = atSea ? y > 760 : y > 440;
    if (under !== this.#under) this.#spray.burst(across, ((atSea ? 800 : 464) - top) * unit);
    this.#under = under;
  }

  paint(time: number): void {
    const {clientWidth, clientHeight} = this.#stage.picture;
    this.#painted = time;
    this.#water.draw(time, this.#camera, clientWidth, clientHeight);
    this.#crest.draw(time, this.#camera, clientWidth, clientHeight);
  }

  tick(time: number): void {
    if (time - this.#painted > 90) this.paint(time);
    this.#fish.swim(this.#speed);
    this.#speed *= 0.94;
    this.#spray.step();
  }
}
