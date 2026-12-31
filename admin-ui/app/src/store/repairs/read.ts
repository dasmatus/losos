import type { Repairs } from "@/graph/box/repairs-types";
import { repairsStatus } from "@/graph/box/repairs";
import { partRead } from "@/screens/settings/box-read";

/** How often the repairs are asked for again, in milliseconds. */
enum Every {
  Running = 5_000,
  Idle = 30_000,
}

/** The repairs, null on a box that has none or did not answer. */
export const repairsRead = partRead<Repairs | null>("store repairs", {
  ask: async () => {
    const repairs = await repairsStatus();
    return repairs.enabled === true ? repairs : null;
  },
  refused: (_error, last) => last ?? null,
  next: (repairs) => (repairs === null ? null : repairs.running === null ? Every.Idle : Every.Running),
});
