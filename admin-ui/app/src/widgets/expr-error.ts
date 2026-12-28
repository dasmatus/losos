/* Why an expression could not be read or worked out. */

/** A message meant for the person typing the expression, not for a log. */
export class ExprError extends Error {
  /** 0-based offset into the source, when the failure has a place. */
  readonly #at: number | null;
  get at() { return this.#at; }

  constructor(message: string, at: number | null = null) {
    super(message);
    this.name = "ExprError";
    this.#at = at;
  }
}
