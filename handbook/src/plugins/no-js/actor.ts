import type {Point} from '../../components/lander/arc';
import {Ruler} from './ruler';

/** Attributes a scene sets that CSS animates under another name or unit. */
const inCss: Record<string, (value: string) => string> = {
  transform: (value) =>
    value
      .trim()
      .replace(/translate\((\S+) (\S+)\)/, 'translate($1px,$2px)')
      .replace(/rotate\((\S+)\)/, 'rotate($1deg)')
      .replace(/ (scale|rotate)/g, '$1'),
  cx: (value) => `${value}px`,
  cy: (value) => `${value}px`,
};

const tidy = (value: string): string => value.replace(/-?\d+\.\d+(?:e-?\d+)?/g, (one) => String(Number(Number(one).toFixed(3))));

/** Stands in for one element of a drawing while the build acts a scene out,
 * and remembers what the scene did to it, as CSS. */
export class Actor {
  readonly #did = new Map<string, string>();
  get did() { return this.#did; }
  readonly #style: Record<string, string>;
  get style() { return this.#style; }
  #ruler?: Ruler;

  readonly #attributes: Record<string, string>;
  constructor(attributes: Record<string, string>) {
    this.#attributes = attributes;
    this.#style = new Proxy({}, {
      set: (_, name: string, value: string) => {
        this.#did.set(name.replace(/[A-Z]/g, (one) => `-${one.toLowerCase()}`), tidy(value));
        return true;
      },
    });
  }

  getAttribute(name: string): string {
    return this.#attributes[name];
  }

  setAttribute(name: string, value: string): void {
    this.#did.set(name, tidy(inCss[name]?.(value) ?? value));
  }

  getTotalLength(): number {
    this.#ruler ??= new Ruler(this.#attributes.d);
    return this.#ruler.length;
  }

  getPointAtLength(length: number): Point {
    this.#ruler ??= new Ruler(this.#attributes.d);
    return this.#ruler.at(length);
  }
}
