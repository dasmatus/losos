import type { SettingsResponse } from "@/lib/api";
import { HiveSection } from "./hive-section";
import { SwarmSection } from "./swarm-section";

/* What the boxes do together on Settings › Mesh, in the order it builds up:
 * the pairing, and the Docker Swarm that rests on it. The storage they have
 * in common is on the Storage page (mesh-storage.tsx). */

export function TogetherSections({ locked, saved }: { locked: boolean; saved: SettingsResponse | null }) {
  const runs = saved === null || saved.sharingLocally || saved.clusterEnable;
  return (
    <>
      <HiveSection locked={locked} />
      <SwarmSection locked={locked} runs={runs} />
    </>
  );
}
