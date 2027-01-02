import * as React from "react";
import { Button } from "@/components/ui/button";
import { HelpLink } from "@/components/ui/help-link";
import { Spinner } from "@/components/ui/progress";
import { toast } from "@/components/ui/toast";
import { postEdgePath, useMe } from "@/lib/api";
import type { JoiningState } from "@/lib/edge-manage";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection, Row, RowText } from "./rows";
import type { EdgeView } from "./use-edge";

const reasons: Record<JoiningState, MessageKey> = {
  waiting: "managed.joining.waiting",
  silent: "managed.joining.silent",
  nameTaken: "managed.joining.nameTaken",
  refused: "managed.joining.refused",
  managesNone: "managed.joining.managesNone",
};

/** The gateway an administrator connected the box to, until it takes the
 *  box. Until then the box keeps its own settings, and this row says what it
 *  waits for. */
export function JoiningGateway({ view }: { view: EdgeView }) {
  const t = useT();
  const admin = useMe()?.admin === true;
  const [busy, setBusy] = React.useState(false);
  const joining = view.edge?.manage?.joining ?? null;
  if (joining === null) return null;
  const edge = view.edge?.edges.find((candidate) => candidate.url === joining.url);
  const name = edge?.member ?? edge?.name ?? joining.url;
  const cancel = async (): Promise<void> => {
    setBusy(true);
    try {
      await postEdgePath(null);
    } catch (error) {
      toast.error(t("managed.joined.leaveFailed"), error instanceof Error ? error.message : "", { help: "edge-manages-box" });
    } finally {
      setBusy(false);
      view.refresh();
    }
  };
  return (
    <PaneSection title={t("managed.joined.title")} data-testid="joining-gateway">
      <Group>
        <Row last data-joining={joining.state}>
          <RowText
            title={t("managed.joining.row", { name })}
            detail={
              <>
                {t(reasons[joining.state])} <HelpLink entry="edge-manages-box" />
              </>
            }
          />
          <div className="flex shrink-0 items-center gap-3">
            {joining.state === "waiting" && <Spinner size={16} label={t("managed.joining.waiting")} />}
            {admin && (
              <Button size="sm" variant="secondary" disabled={busy} onClick={() => void cancel()}>
                {t("managed.joining.cancel")}
              </Button>
            )}
          </div>
        </Row>
      </Group>
    </PaneSection>
  );
}
