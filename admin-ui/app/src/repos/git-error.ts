/* What LosOS Repos answers when it refuses a call. */

export class GitError extends Error {
  readonly #status: number;
  get status() { return this.#status; }
  constructor(
    status: number,
    message: string,
  ) {
    super(message);
    this.#status = status;
  }
}
