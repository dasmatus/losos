/** A call LosOS Cloud refused, with its status and its own word for why. */
export class CloudError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    /** What else the refusal said, by name. */
    readonly details: Record<string, unknown> = {},
  ) {
    super(message);
  }
}
