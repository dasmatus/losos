/** One value of an animated property: a string with numbers in it, such as
 * `translate(3px,4px)`. All of a track's values have the same words. */
type Frame = {at: number; value: string};

const number = /-?\d+(?:\.\d+)?(?:e-?\d+)?/g;
const numbersIn = (value: string): number[] => (value.match(number) ?? []).map(Number);
const wordsOf = (value: string): string => value.replace(number, '#');

/** Turns a function of the scroll into the fewest keyframes that keep every
 * number within `slack` of it. A jump gets two frames a hair apart. */
export class Track {
  readonly #frames: Frame[] = [];
  get frames() { return this.#frames; }

  readonly #read: (at: number) => string;
  readonly #slack: number;
  readonly #pieces: number;
  get pieces() { return this.#pieces; }
  constructor(
    read: (at: number) => string,
    slack: number,
    pieces = 240,
  ) {
    this.#read = read;
    this.#slack = slack;
    this.#pieces = pieces;
    const seen: Frame[] = [this.frame(0)];
    for (let piece = 1; piece <= pieces; piece++) this.split(seen, seen.at(-1)!, this.frame(piece / pieces));
    this.#frames.push(...this.thin(seen));
  }

  frame(at: number): Frame {
    return {at, value: this.#read(at)};
  }

  /** Whether `middle` is where a straight line from `from` to `to` passes. */
  straight(from: Frame, middle: Frame, to: Frame, slack = this.#slack): boolean {
    if (from.value === to.value) return middle.value === from.value;
    if (wordsOf(from.value) !== wordsOf(to.value) || wordsOf(middle.value) !== wordsOf(to.value)) return false;
    const part = (middle.at - from.at) / (to.at - from.at);
    const [before, now, after] = [from, middle, to].map((frame) => numbersIn(frame.value));
    return now.every((one, index) => Math.abs(before[index] + (after[index] - before[index]) * part - one) <= slack);
  }

  split(seen: Frame[], from: Frame, to: Frame): void {
    if (to.at - from.at > 2e-5) {
      const middle = this.frame((from.at + to.at) / 2);
      if (!this.straight(from, middle, to, this.#slack / 2)) {
        this.split(seen, from, middle);
        this.split(seen, middle, to);
        return;
      }
    }
    seen.push(to);
  }

  thin(seen: Frame[]): Frame[] {
    const kept = [seen[0]];
    let start = 0;
    for (let next = 2; next < seen.length; next++) {
      const between = seen.slice(start + 1, next);
      if (between.every((frame) => this.straight(seen[start], frame, seen[next]))) continue;
      start = next - 1;
      kept.push(seen[start]);
    }
    return [...kept, seen.at(-1)!];
  }

  get moves(): boolean {
    return this.#frames.some((frame) => frame.value !== this.#frames[0].value);
  }

  /** The body of a @keyframes rule for `property`. */
  css(property: string): string {
    const body = new Map<string, string>();
    for (const {at, value} of this.#frames) body.set(`${Number((at * 100).toFixed(3))}%`, value);
    return [...body].map(([at, value]) => `${at}{${property}:${value}}`).join('');
  }
}
