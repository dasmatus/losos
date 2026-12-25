import {mix, smooth, span} from '../lander/math';
import {fade, part, parts, put, type Draw} from './acting';
import {Office} from './office';

type Point = [number, number];

/** The ways a file takes between its store and the two desks. */
const lanes: Record<Office, Point[][]> = {
  [Office.Rented]: [
    [[330, 140], [330, 222], [128, 222], [128, 420]],
    [[330, 140], [330, 222], [400, 222], [400, 420]],
  ],
  [Office.Owned]: [
    [[480, 460], [480, 408], [128, 408], [128, 270]],
    [[480, 460], [480, 408], [400, 408], [400, 270]],
  ],
};

function along(lane: Point[], way: number): Point {
  const spot = Math.min(lane.length - 1.001, way * (lane.length - 1));
  const corner = Math.floor(spot);
  const [from, to] = [lane[corner], lane[corner + 1]];
  return [mix(from[0], to[0], spot - corner), mix(from[1], to[1], spot - corner)];
}

/** One office's day: its files, its internet line, the letter and the new
 * colleague, each at its hour of the scroll. */
class OfficeDay {
  readonly #svg: SVGSVGElement;
  readonly #rented: boolean;

  readonly #office: Office;
  get office() { return this.#office; }
  constructor(
    root: HTMLElement,
    office: Office,
  ) {
    this.#office = office;
    this.#svg = part<SVGSVGElement>(root, office);
    this.#rented = office === Office.Rented;
  }

  draw(at: number): void {
    this.cutTheLine(span(at, 0.33, 0.35) - span(at, 0.475, 0.495));
    this.bringTheOrder(at);
    this.moveFiles(at);
    this.welcome(at);
  }

  cutTheLine(cut: number): void {
    const dead = this.#rented ? cut : 0;
    parts(this.#svg, 'cut').forEach((one) => fade(one, cut));
    parts(this.#svg, 'lost').forEach((one) => fade(one, dead));
    parts(this.#svg, 'work').forEach((one) => fade(one, 1 - dead));
    parts(this.#svg, 'screen').forEach((one) => one.setAttribute('fill', dead > 0.5 ? '#3b4a55' : 'var(--accent)'));
    parts(this.#svg, 'sheet').forEach((one) => one.setAttribute('visibility', dead > 0.5 ? 'hidden' : 'visible'));
  }

  bringTheOrder(at: number): void {
    const letter = part(this.#svg, 'order');
    const come = smooth(span(at, 0.5, 0.58));
    const lean = 1 - come;
    if (this.#rented) put(letter, mix(-140, 262, come), mix(90, 146, come), `rotate(${lean * -14}) scale(1.35)`);
    else put(letter, mix(760, 576, come), mix(300, 350, come), `rotate(${lean * 14}) scale(1.35)`);
    fade(letter, Math.min(come * 8, 1 - span(at, 0.65, 0.68)));
  }

  /** Files go back and forth all day. While the order stands, the rented
   * office's files leave for whoever sent it. */
  moveFiles(at: number): void {
    const taken = this.#rented && at > 0.55 && at < 0.68;
    parts(this.#svg, 'sheet').forEach((sheet, index) => {
      const way = (at * (taken ? 26 : 22) + index / 4) % 1;
      if (taken) {
        put(sheet, mix(370, 690, way), 146 - Math.sin(way * 3) * 26, 'scale(.95)');
        fade(sheet, Math.min(1 - span(at, 0.65, 0.68), way * 6));
        return;
      }
      const [x, y] = along(lanes[this.#office][index % 2], index < 2 ? way : 1 - way);
      put(sheet, x, y + 12, 'scale(.68)');
      fade(sheet, Math.min(1, way * 8, (1 - way) * 8));
    });
  }

  welcome(at: number): void {
    const here = smooth(span(at, 0.67, 0.725));
    const colleague = part(this.#svg, 'colleague');
    put(colleague, (1 - here) * 160, 0);
    fade(colleague, here);
    parts(this.#svg, 'badge').forEach((one, index) => {
      fade(one, smooth(span(at, 0.69 + index * 0.012, 0.715 + index * 0.012)));
    });
  }
}

export function spendTheDay(root: HTMLElement): Draw {
  const days = [new OfficeDay(root, Office.Rented), new OfficeDay(root, Office.Owned)];
  return (at) => days.forEach((day) => day.draw(at));
}
