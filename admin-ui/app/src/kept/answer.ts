/* One answer the page has read from the box, kept after the page that asked
 * for it is gone. A second visit draws it at once and asks again behind it. */

/** Reads the answer. `last` is what is kept now, for a read that fails. */
export type Load<T> = (last: T | undefined) => Promise<T>;

export enum Pace {
  /** How long a page may be waited for before it says so. */
  PatienceMs = 5000,
  /** How long a page is held for one of its cards, before it goes without. */
  CardMs = 1000,
  /** An answer younger than this is not asked for again. */
  FreshMs = 1000,
}

/** A promise that says it has settled, which is how React's `use` reads one
 *  without a pause. */
type Ready = Promise<void> & { status?: "fulfilled"; value?: undefined };

export interface Held<T> {
  readonly value: T;
}

export class Answer<T> {
  readonly #load: Load<T>;
  readonly #ready: Ready;
  #settle = () => {};
  readonly #listeners = new Set<() => void>();
  #held: Held<T> | null = null;
  #failed: { error: unknown } | null = null;
  #late = false;
  #turn = 0;
  #at = 0;
  #patience: ReturnType<typeof setTimeout> | undefined;

  constructor(load: Load<T>, patience: Pace = Pace.PatienceMs) {
    this.#load = load;
    this.#ready = new Promise((settle) => {
      this.#settle = settle;
    });
    this.#patience = setTimeout(() => {
      this.#late = true;
      this.#tell();
    }, patience);
    void this.ask();
  }

  /** Settles with the first answer, its failure, or the end of patience. */
  get ready(): Promise<void> {
    return this.#ready;
  }

  readonly held = (): Held<T> | null => this.#held;

  /** Why there is no answer, once `ready` has settled without one. */
  readonly failed = (): { error: unknown } | null => this.#failed;

  readonly late = (): boolean => this.#late && this.#held === null;

  readonly subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  /** Whether a page is showing it. */
  readonly shown = (): boolean => this.#listeners.size > 0;

  /** Ask again. The newest question wins, and so does a `put` after it. */
  async ask(): Promise<void> {
    const turn = ++this.#turn;
    this.#at = Date.now();
    try {
      const value = await this.#load(this.#held?.value);
      if (turn === this.#turn) this.#keep(value);
    } catch (error) {
      if (turn !== this.#turn) return;
      // What is on screen stays; only a page with nothing to show fails.
      if (this.#held === null) this.#failed = { error };
      this.#tell();
    }
  }

  /** Ask again, unless the answer has only just come or the first question
   *  is still out: the box would do the work twice and be heard later. */
  refresh(): void {
    if (this.#held === null && this.#failed === null) return;
    if (Date.now() - this.#at >= Pace.FreshMs) void this.ask();
  }

  /** What the page itself made of the answer: a row added, a name changed. */
  readonly put = (next: T | ((last: T) => T)): void => {
    const change = typeof next === "function" ? (next as (last: T) => T) : () => next;
    if (this.#held === null && typeof next === "function") return;
    this.#turn += 1;
    this.#keep(change(this.#held?.value as T));
  };

  #keep(value: T): void {
    this.#held = { value };
    this.#failed = null;
    this.#tell();
  }

  #tell(): void {
    clearTimeout(this.#patience);
    this.#ready.status = "fulfilled";
    this.#settle();
    for (const listener of this.#listeners) listener();
  }
}
