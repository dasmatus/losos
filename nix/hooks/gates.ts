// Whole gates shared by pre-commit and pre-push: the workspace's rustfmt
// check and CI's eval lane, every step of it.

import * as path from "node:path";
import { hookNeedNix, hookNix } from "./nix.ts";
import { run } from "./run.ts";
import { hookFlake, hookRoot } from "./state.ts";
import { hookBun, hookCargo, hookInputs } from "./tools.ts";

/** rustfmt --check over the whole workspace, as CI's clippy job does on a PR. */
export function hookFmtAll(): Promise<number> {
  return hookCargo(["fmt", "--all", "--check"]);
}

/** The eval lane: CI's eval job, every step of it. */
export async function hookEvalChecks(): Promise<void> {
  await run("flake-inputs", hookInputs);
  await run("check-flake", async () => {
    if (hookNeedNix() !== 0) return 127;
    return hookBun([path.join(hookRoot(), "nix/check-flake.ts")]);
  });
  for (const cfg of ["install", "iso", "edge-gateway"]) {
    await run(
      `eval-${cfg}`,
      hookNix([
        "nix",
        "eval",
        "--raw",
        `${hookFlake()}#nixosConfigurations.${cfg}.config.system.build.toplevel.drvPath`,
      ]),
    );
  }
  await run(
    "eval-iso-image",
    hookNix([
      "nix",
      "path-info",
      "--derivation",
      `${hookFlake()}#nixosConfigurations.iso.config.system.build.isoImage`,
    ]),
  );
  await run("eval-edge-qcow2", hookNix(["nix", "path-info", "--derivation", `${hookFlake()}#losos-disk-edge-qcow2`]));
}
