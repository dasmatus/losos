/* Every answer the pages keep, by name. They are held in memory only, so a
 * closed tab leaves nothing behind, and they go when the person does. */
import { Answer, type Load, type Pace } from "./answer";

enum Room {
  Answers = 200,
}

export class Kept {
  readonly #answers = new Map<string, Answer<unknown>>();
  readonly #listeners = new Set<() => void>();
  #cleared = 0;

  /** The answer called `key`, asked for now if nobody has yet. */
  of<T>(key: string, load: Load<T>, patience?: Pace): Answer<T> {
    const known = this.find<T>(key);
    if (known !== undefined) return known;
    const made = new Answer(load, patience);
    this.#answers.set(key, made as unknown as Answer<unknown>);
    this.#makeRoom();
    return made;
  }

  find<T>(key: string): Answer<T> | undefined {
    const known = this.#answers.get(key);
    if (known === undefined) return undefined;
    // Last used, last to go.
    this.#answers.delete(key);
    this.#answers.set(key, known);
    return known as unknown as Answer<T>;
  }

  /** Forget everything: someone else is here now, or nobody is. */
  clear(): void {
    this.#answers.clear();
    this.#cleared += 1;
    for (const listener of this.#listeners) listener();
  }

  /** Asks again for what is on screen and has a key `about` takes. */
  askShown(about: (key: string) => boolean): void {
    for (const [key, answer] of this.#answers) if (answer.shown() && about(key)) void answer.ask();
  }

  /** Forgets every answer whose key `about` takes. */
  forget(about: (key: string) => boolean): void {
    for (const key of this.#answers.keys()) if (about(key)) this.#answers.delete(key);
  }

  forgetRefused(): void {
    for (const [key, answer] of this.#answers) if (answer.failed() !== null) this.#answers.delete(key);
  }

  readonly cleared = (): number => this.#cleared;

  readonly subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  #makeRoom(): void {
    for (const key of this.#answers.keys()) {
      if (this.#answers.size <= Room.Answers) return;
      this.#answers.delete(key);
    }
  }
}
