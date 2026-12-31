/**
 * An answer kept in memory for ten minutes. Anyone may ask a function, and
 * the free plan pays for the time Postgres is awake.
 */
export class Kept<Value> {
  readonly #held = new Map<string, { until: number; value: Promise<Value> }>();
  readonly #now: () => number;

  constructor(now: () => number = Date.now) {
    this.#now = now;
  }

  get(key: string, load: () => Promise<Value>): Promise<Value> {
    const held = this.#held.get(key);
    if (held && held.until > this.#now()) return held.value;
    const value = load();
    this.#held.set(key, { until: this.#now() + 600_000, value });
    value.catch(() => this.#held.delete(key));
    return value;
  }

  forget(): void {
    this.#held.clear();
  }
}
