import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { partRead, usePartRead } from "./box-read";
import { JobsSection } from "./jobs-section";
import { Group, GroupCaption, PaneSection } from "./rows";
import { getSwarm, type SwarmStatus } from "./swarm-api";
import { swarmDown } from "./swarm-parts";
import { SwarmStates } from "./swarm-state";

/* Settings › Mesh › Docker Swarm: this box's place in the Swarm and its
 * nodes, from GET /api/swarm. There is nothing to press here. The box
 * starts, joins and leaves the Swarm by itself, by the switch under This
 * network (local-share.tsx), so the state is read again every half minute.
 * `runs` is whether the saved settings start its Docker at all: with it off,
 * a daemon that does not answer is a box in no Swarm, not a fault. */

enum Pace {
  Recheck = 30_000,
}

export const swarmRead = partRead<SwarmStatus>("swarm", {
  ask: () => getSwarm(),
  refused: () => swarmDown(),
  next: () => Pace.Recheck,
});

export function SwarmSection({ locked, runs }: { locked: boolean; runs: boolean }) {
  const t = useT();
  const me = useMe();
  const admin = me === null || me.admin === true;
  const { state: view } = usePartRead(swarmRead);

  return (
    <>
      <PaneSection data-testid="mesh-swarm" title={t("swarm.title")} hint={t("swarm.caption")}>
        <Group>
          <SwarmStates view={view} runs={runs} />
        </Group>
        <GroupCaption>{t("swarm.caption")}</GroupCaption>
      </PaneSection>
      {admin && <JobsSection locked={locked} />}
    </>
  );
}
