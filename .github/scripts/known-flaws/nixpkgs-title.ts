// How nixpkgs titles the pull requests that update a package.

/** Names whose updates carry another title than the package's own. */
enum Batch {
  linux = "kernel updates for",
}

export class NixpkgsTitle {
  private readonly batch: string | undefined;

  constructor(private readonly name: string) {
    this.batch = Object.hasOwn(Batch, name) ? Batch[name as keyof typeof Batch] : undefined;
  }

  /** The words to search titles for. The search ignores punctuation. */
  words(): string[] {
    return [this.name, ...(this.batch ? [this.batch] : [])].map((words) => `in:title "${words}"`);
  }

  /** Whether a title found is about this package: `a:`, `python3Packages.a:` or its batch. */
  fits(title: string): boolean {
    if (this.batch && title.toLowerCase().startsWith(this.batch)) return true;
    const [attribute, rest] = title.split(":", 2);
    return rest !== undefined && (attribute === this.name || attribute.endsWith(`.${this.name}`));
  }
}
