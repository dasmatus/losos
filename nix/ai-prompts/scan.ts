// Finds a system prompt sent to a model without the rule on wording
// (backend/plugins/ai-guard/src/writing.rs).

export class AiPrompts {
  readonly #message = /["']?role["']?\s*:\s*["']system["']\s*,\s*["']?content["']?\s*:(?!\s*Writing::(?:with|left_to)\()/g;

  /** The files this rule reads: product code, not tests. */
  static reads(path: string): boolean {
    if (/(^|\/)tests?(\/|\.)|\.(test|unit|browser)\.tsx?$/.test(path)) return false;
    return /^(backend|edge|admin-ui|tools)\/.*\.(rs|tsx?)$/.test(path);
  }

  /** The lines that hold a system message without `Writing::with`. */
  scan(source: string): number[] {
    return [...source.matchAll(this.#message)].map((match) => source.slice(0, match.index).split("\n").length);
  }
}
