import type { MessageKey } from "@/lib/i18n";
import type { EdgeView } from "./use-edge";

/* Features that work only through a LosOS edge. lososd refuses to turn one
 * on with none in reach (backend/edge-core/src/edge_only.rs), so its switch says that
 * before it is touched. One that is already on can always be turned off. */

enum EdgeOnly {
  T3Code = "t3code.enable",
}

/** Why the switch of `name` cannot be turned on for want of an edge, or null. */
export function edgeMissing(
  name: string,
  on: boolean,
  { edge, blocked }: Pick<EdgeView, "edge" | "blocked">,
): MessageKey | null {
  if (on || !blocked || !Object.values<string>(EdgeOnly).includes(name)) return null;
  return edge?.edgeless === true ? "panes.mesh.edge.edgelessNeeded" : "panes.mesh.edge.needed";
}
