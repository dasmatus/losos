// Which of the derivations Nix would build are programs, and not the small
// files every box writes for itself: its units, scripts and settings.

/** The part of `nix derivation show` this reads. */
export type Derivation = {
  env?: Record<string, string>;
  structuredAttrs?: Record<string, unknown>;
  outputs?: Record<string, { hash?: string }>;
};

export class Programs {
  /** The derivations under "will be built" in the output of a dry run. */
  static planned(output: string): string[] {
    const lines = output.split("\n");
    const start = lines.findIndex((line) => /derivations? will be built:$/.test(line));
    if (start < 0) return [];
    const rest = lines.slice(start + 1);
    const end = rest.findIndex((line) => !/^\s+\/nix\/store\/\S+\.drv$/.test(line));
    return (end < 0 ? rest : rest.slice(0, end)).map((line) => line.trim());
  }

  /** A download, or a build from source that is not meant for the box. */
  static is(derivation: Derivation): boolean {
    const set: Record<string, unknown> = { ...derivation.env, ...derivation.structuredAttrs };
    if (Object.values(derivation.outputs ?? {}).some((output) => output.hash !== undefined)) return true;
    return Boolean(set.src || set.srcs) && !set.preferLocalBuild;
  }

  /** The names of the programs among `derivations`, without their hashes. */
  static names(derivations: Record<string, Derivation>): string[] {
    return Object.entries(derivations)
      .filter(([, derivation]) => Programs.is(derivation))
      .map(([path]) => path.replace(/^.*\/?[a-z0-9]{32}-/, "").replace(/\.drv$/, ""))
      .sort();
  }
}
