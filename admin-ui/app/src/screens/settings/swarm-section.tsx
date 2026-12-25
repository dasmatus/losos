import * as React from "react";

import { toast } from "@/components/ui/toast";
import { isAbort, useMe } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { JobsSection } from "./jobs-section";
import { Group, GroupCaption, PaneSection } from "./rows";
import { getSwarm, initSwarm, joinSwarm, leaveSwarm, type SwarmStatus } from "./swarm-api";
import { JoinDialog } from "./swarm-join";
import { said, swarmDown } from "./swarm-parts";
import { SwarmStates } from "./swarm-state";

/* Settings › Mesh › Docker Swarm: this box's place in the Swarm mesh,
 * its tokens and nodes, and starting, joining or leaving one. Tokens are
 * shown only to administrators; nodes and cluster details come from
 * GET /api/swarm. */

export function SwarmSection({ locked }: { locked: boolean }) {
  const t = useT();
  const me = useMe();
  const admin = me === null || me.admin === true;
  const [view, setView] = React.useState<SwarmStatus | null>(null);
  const [busy, setBusy] = React.useState<string | null>(null);
  const [open, setOpen] = React.useState(false);
  const canAct = admin && !locked && busy === null;

  React.useEffect(() => {
    const ctl = new AbortController();
    getSwarm(ctl.signal)
      .then(setView)
      .catch((e: unknown) => {
        if (!isAbort(e)) setView(swarmDown());
      });
    return () => ctl.abort();
  }, []);

  const act = async (
    key: string,
    call: () => Promise<SwarmStatus>,
    done: MessageKey,
    failed: MessageKey,
  ): Promise<boolean> => {
    setBusy(key);
    try {
      setView(await call());
      toast.done(t(done));
      return true;
    } catch (e: unknown) {
      toast.error(t(failed), said(e), { help: "index" });
      return false;
    } finally {
      setBusy(null);
    }
  };

  return (
    <>
    <PaneSection data-testid="mesh-swarm" title={t("swarm.title")} hint={t("swarm.caption")}>
      <Group>
        <SwarmStates
          view={view}
          admin={admin}
          canAct={canAct}
          busy={busy}
          onStart={() => void act("start", () => initSwarm(), "swarm.started", "swarm.startFailed")}
          onJoin={() => setOpen(true)}
          onLeave={() => void act("leave", leaveSwarm, "swarm.left", "swarm.leaveFailed")}
        />
      </Group>
      <GroupCaption>{t("swarm.caption")}</GroupCaption>
      <JoinDialog
        open={open}
        onOpenChange={setOpen}
        locked={locked}
        pending={busy === "join"}
        onJoin={(manager, token) =>
          act("join", () => joinSwarm(manager, token), "swarm.joined", "swarm.joinFailed")
        }
      />
    </PaneSection>
    {admin && <JobsSection locked={locked} />}
    </>
  );
}
