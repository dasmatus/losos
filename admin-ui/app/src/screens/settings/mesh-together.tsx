import { HiveSection } from "./hive-section";
import { MeshStorage } from "./mesh-storage";
import { SwarmSection } from "./swarm-section";

/* What the boxes do together on Settings › Mesh, in the order it builds up:
 * the storage they have in common, the pairing it rests on, and the Docker
 * Swarm that runs on both. */

export function TogetherSections({ locked }: { locked: boolean }) {
  return (
    <>
      <MeshStorage locked={locked} />
      <HiveSection locked={locked} />
      <SwarmSection locked={locked} />
    </>
  );
}
