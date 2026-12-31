import type { MessageKey } from "@/lib/i18n";

/** Why there are no hints, in words for a person. */
export class HintsFailure extends Error {
  readonly #key: MessageKey;

  constructor(key: MessageKey) {
    super(key);
    this.#key = key;
  }

  get key(): MessageKey {
    return this.#key;
  }
}
