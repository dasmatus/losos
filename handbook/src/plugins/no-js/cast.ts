import {Actor} from './actor';

/** A drawing's moving parts, by the names their data-part gives them. */
export class Cast {
  readonly #parts = new Map<string, Actor[]>();
  get parts() { return this.#parts; }
  /** A drawing inside this one that names parts of its own (an office). */
  readonly #inner = new Map<string, Cast>();
  get inner() { return this.#inner; }

  querySelector(selector: string): Cast | Actor | undefined {
    const name = this.name(selector);
    return this.#inner.get(name) ?? this.#parts.get(name)?.[0];
  }

  querySelectorAll(selector: string): Actor[] {
    return this.#parts.get(this.name(selector)) ?? [];
  }

  name(selector: string): string {
    return /data-part='([^']+)'/.exec(selector)![1];
  }

  add(name: string, attributes: Record<string, string>): number {
    const all = this.#parts.get(name) ?? [];
    this.#parts.set(name, all);
    return all.push(new Actor(attributes)) - 1;
  }
}

/** Reads the cast of every scene out of a built page and numbers its parts
 * in the page (data-nth), so that a rule can name one of them. */
export class Casting {
  readonly #scenes = new Map<string, Cast>();
  get scenes() { return this.#scenes; }
  #now?: Cast;

  read(html: string): string {
    return new HTMLRewriter()
      .on('[data-scene]', {
        element: (el) => {
          this.#now = new Cast();
          this.#scenes.set(el.getAttribute('data-scene')!, this.#now);
          el.onEndTag(() => (this.#now = undefined));
        },
      })
      .on('[data-scene] [data-part]', {element: (el) => this.meet(el)})
      .transform(html);
  }

  meet(el: HTMLRewriterTypes.Element): void {
    const name = el.getAttribute('data-part')!;
    const scene = this.#now!;
    if (el.tagName === 'svg' && name !== 'view') {
      const drawing = new Cast();
      scene.inner.set(name, drawing);
      this.#now = drawing;
      el.onEndTag(() => (this.#now = scene));
      return;
    }
    el.setAttribute('data-nth', String(scene.add(name, Object.fromEntries(el.attributes))));
  }
}
