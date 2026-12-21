// pre-commit's line gate: nix/check-lines.ts on the staged files, and
// nix/line-limit.json brought down to the ones that got shorter.

import { run } from "./run.ts";
import { currentHookTree, hookGit, setHookTree } from "./state.ts";
import { hookBun } from "./tools.ts";

/** The line gate for the staged paths. With `writable`, a file that got
 *  shorter takes its recorded length down with it: the update is staged
 *  with the commit, so none leaves the baseline behind. */
export async function hookLineLimit(staged: string[], writable: boolean): Promise<void> {
  await run("line-limit", async () => {
    const checked = await hookBun(["nix/check-lines.ts", ...staged]);
    if (checked !== 0 || !writable) return checked;
    const updated = await hookBun(["nix/check-lines.ts", "--update", ...staged]);
    if (updated !== 0) return updated;
    hookGit(["add", "nix/line-limit.json"]);
    const tree = hookGit(["write-tree"]);
    if (tree === currentHookTree()) return 0;
    // The commit holds the lowered lengths from here on: the checks after
    // this and the pre-commit record name that tree.
    setHookTree(tree);
    console.log("  line-limit: nix/line-limit.json updated for the staged files, and staged");
    return 0;
  });
}
