/* The key this device seals its own frames with. */

import { randomKey, ratchet, frameKeys, clearBytes, encryptFrame, type Kind, type FrameKeys } from './e2ee';

/* The key this browser sends with. Counters restart with every new key, and
 * a key is ratcheted long before its counter could wrap. */
export class SendKey {
  #key: Uint8Array;
  get key() { return this.#key; }
  #index: number;
  get index() { return this.#index; }
  private derived: Promise<FrameKeys>;
  private counters: Record<Kind, number> = { audio: 0, video: 0 };

  constructor(key: Uint8Array = randomKey(), index = 0) {
    this.#key = key.slice();
    this.#index = index & 0xff;
    this.derived = frameKeys(this.#key);
  }

  async ratchet(): Promise<void> {
    this.replace(await ratchet(this.#key), this.#index + 1);
  }

  rotate(): void {
    this.replace(randomKey(), this.#index + 1);
  }

  private replace(key: Uint8Array, index: number): void {
    this.#key.fill(0);
    this.#key = key;
    this.#index = index & 0xff;
    this.derived = frameKeys(key);
    this.counters = { audio: 0, video: 0 };
  }

  async seal(kind: Kind, frame: Uint8Array, keyframe?: boolean): Promise<Uint8Array> {
    // Taken together before the await, so a ratchet that lands meanwhile
    // cannot pair one key's frame keys with the next key's index.
    const derived = this.derived;
    const index = this.#index;
    const counter = this.counters[kind]++;
    if (counter >= 0xffff_fff0) throw new Error('frame counter exhausted');
    const keys = await derived;
    return encryptFrame(keys[kind], index, counter, frame, clearBytes(kind, frame, keyframe));
  }
}
