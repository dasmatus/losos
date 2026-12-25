/* Why a key or a sealed letter could not be opened. */

export class ImportProblem extends Error {
  readonly #kind: "notPrivate" | "wrongPassphrase" | "otherAddress" | "noEncryption";
  get kind() { return this.#kind; }
  readonly #detail: string;
  get detail() { return this.#detail; }
  constructor(
    kind: "notPrivate" | "wrongPassphrase" | "otherAddress" | "noEncryption",
    detail = "",
  ) {
    super(kind);
    this.#kind = kind;
    this.#detail = detail;
  }
}

export class CannotOpen extends Error {
  readonly #kind: "locked" | "notForMe" | "broken";
  get kind() { return this.#kind; }
  constructor(kind: "locked" | "notForMe" | "broken") {
    super(kind);
    this.#kind = kind;
  }
}
