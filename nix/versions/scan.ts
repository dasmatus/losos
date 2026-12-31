// Versions of LosOS written by hand, where nix/version.nix should answer.
// Other people's software keeps its own version: only packages named losos
// and the members of the Bun workspace are read.

/** Other people's software built here under a losos name. */
enum Others {
  Stalwart = "losos-stalwart",
}

export class HandVersions {
  /** The losos packages of a Nix file that name their version themselves. */
  static inNix(text: string): string[] {
    const packages = text.matchAll(/\bpname = "(losos[^"]*)";\s*(?:#[^\n]*\s*)*version = "([^"$]+)"/g);
    const others = Object.values(Others) as string[];
    return [...packages].filter((found) => !others.includes(found[1] ?? "")).map((found) => `${found[1]} says ${found[2]}`);
  }

  /** What a workspace member's package.json says, or nothing. */
  static inPackage(manifest: { name?: string; version?: string }): string[] {
    return manifest.version === undefined ? [] : [`${manifest.name} says ${manifest.version}`];
  }
}
