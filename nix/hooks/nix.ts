// The nix checks: a missing nix is a loud failure, never a silent pass, and
// the message names the check that needed it.

import { type CheckFn } from "./run.ts";
import { checkSink, spawnC, toLog } from "./spawn.ts";
import { findOnPath } from "./tools.ts";

/** The one message a check prints when nix it builds or evaluates the
 *  flake with is not on PATH. `check` is the check's name. */
function nixMissingMessage(check: string): string {
  return (
    `nix is not installed: ${check} builds or evaluates the flake; ` +
    "enter `devenv shell` or `nix develop` (https://nixos.org/download) and push again"
  );
}

/** The check currently running, when called from inside one. */
function currentCheckName(): string {
  return checkSink.getStore()?.name ?? "check";
}

/** A check that runs `argv` with nix: when nix is not on PATH it fails
 *  loudly with exit 127 and the nix-missing message naming this check,
 *  never silently passes. */
export function hookNix(argv: string[]): CheckFn {
  return async () => {
    if (!findOnPath("nix")) {
      const message = nixMissingMessage(currentCheckName());
      toLog(message);
      console.error(message);
      return 127;
    }
    return spawnC(argv);
  };
}

/** The eval and build checks need nix itself. */
export function hookNeedNix(): number {
  if (!findOnPath("nix")) {
    const message = nixMissingMessage(currentCheckName());
    toLog(message);
    console.error(message);
    return 127;
  }
  return 0;
}
