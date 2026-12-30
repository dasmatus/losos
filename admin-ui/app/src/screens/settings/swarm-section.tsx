import * as React from "react";

import { isAbort, useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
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

export function SwarmSection({ locked, runs }: { locked: boolean; runs: boolean }) {
  const t = useT();
  const me = useMe();
  const admin = me === null || me.admin === true;
  const [view, setView] = React.useState<SwarmStatus | null>(null);

  React.useEffect(() => {
    const ctl = new AbortController();
    const ask = () => {
      getSwarm(ctl.signal)
        .then(setView)
        .catch((e: unknown) => {
          if (!isAbort(e)) setView(swarmDown());
        });
    };
    ask();
    const timer = window.setInterval(ask, Pace.Recheck);
    return () => {
      ctl.abort();
      window.clearInterval(timer);
    };
  }, []);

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
