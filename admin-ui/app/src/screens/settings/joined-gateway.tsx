import * as React from "react";
import { Button } from "@/components/ui/button";
import { HelpLink } from "@/components/ui/help-link";
import { toast } from "@/components/ui/toast";
import { loadMe, postEdgePath, useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { useGateway } from "@/lib/managed";
import { GatewayChanges } from "./gateway-changes";
import { JoiningGateway } from "./joining-gateway";
import { Group, PaneSection, Row, RowText, RowValue } from "./rows";
import type { EdgeView } from "./use-edge";

/** The gateway this box joined or is about to, and what one has changed here, also after
 *  the box left it. */
export function JoinedGateway({ view }: { view: EdgeView }) {
  const me = useMe();
  const managedBy = view.edge?.manage?.managedBy;
  const known = me?.managedBy?.url ?? null;
  // The gateway takes the box seconds after Connect, and the sidebar and the
  // other panes follow what the box says of itself.
  React.useEffect(() => {
    if (me !== null && managedBy !== undefined && managedBy !== known) void loadMe();
  }, [me, managedBy, known]);
  return (
    <>
      <JoiningGateway view={view} />
      <Joined view={view} />
      <GatewayChanges />
    </>
  );
}

/** The edge gateway, in reach or not, and the way out. */
function Joined({ view }: { view: EdgeView }) {
  const t = useT();
  const admin = useMe()?.admin === true;
  const gateway = useGateway();
  const [busy, setBusy] = React.useState(false);
  if (gateway === null) return null;
  const active = view.edge?.manage?.active === true;
  const leave = async (): Promise<void> => {
    setBusy(true);
    try {
      await postEdgePath(null);
      await loadMe();
      toast.done(t("managed.joined.left", { name: gateway.name }));
    } catch (error) {
      toast.error(t("managed.joined.leaveFailed"), error instanceof Error ? error.message : "", { help: "edge-manages-box" });
    } finally {
      setBusy(false);
      view.refresh();
    }
  };
  return (
    <PaneSection title={t("managed.joined.title")} data-testid="joined-gateway">
      <Group>
        <Row last>
          <RowText
            title={t("managed.joined.row", { name: gateway.name })}
            hint={
              <>
                {t("managed.joined.hint")} <HelpLink entry="edge-manages-box" />
              </>
            }
          />
          <div className="flex shrink-0 items-center gap-3">
            {view.edge !== null && (
              <RowValue className={active ? "text-ok" : "text-warn"}>
                {t(active ? "managed.joined.active" : "managed.joined.away")}
              </RowValue>
            )}
            {admin && (
              <Button size="sm" variant="secondary" disabled={busy} onClick={() => void leave()}>
                {t("managed.joined.leave")}
              </Button>
            )}
          </div>
        </Row>
      </Group>
    </PaneSection>
  );
}
