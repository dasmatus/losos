#!/usr/bin/env bun
// Copies the revisions flake.lock pins into devenv.yaml, for every input that
// devenv.yaml pins by commit. devenv.lock is made from that file, and
// nix/check-pins.ts fails when the three disagree.
//
//   bun .github/scripts/devenv-pins.ts

type Lock = { nodes: Record<string, { locked?: { rev?: string } }> };

export class DevenvPins {
  constructor(private readonly lock: Lock) {}

  /** devenv.yaml with each pinned commit replaced by the one of flake.lock's input of that name. */
  follow(yaml: string): string {
    let input = "";
    const lines = yaml.split("\n").map((line) => {
      input = /^ {2}([\w-]+):$/.exec(line)?.[1] ?? input;
      const pinned = /^( {4}url: \S+\/)[0-9a-f]{40}$/.exec(line);
      return pinned ? `${pinned[1]}${this.revision(input)}` : line;
    });
    return lines.join("\n");
  }

  private revision(input: string): string {
    const found = this.lock.nodes[input]?.locked?.rev;
    if (!found) throw new Error(`devenv.yaml pins ${input}, which flake.lock does not have`);
    return found;
  }
}

if (import.meta.main) {
  const pins = new DevenvPins((await Bun.file("flake.lock").json()) as Lock);
  await Bun.write("devenv.yaml", pins.follow(await Bun.file("devenv.yaml").text()));
}
