import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { usePageRead, usePartRead } from "@/screens/settings/box-read";
import { Group, PaneHeader, PaneSection, StackRow } from "@/screens/settings/rows";
import { StatisticsWidget } from "@/statistics/widget";
import { Alert as AlertIcon } from "@keyline-icons/react";
import { BoxRow } from "./box-row";
import { GatewaySection } from "./gateway";
import { boxesRead, edgeStatistics } from "./reads";

/** The edge's first page: its statistics, its own settings and its boxes. */
export function BoxList() {
  const t = useT();
  const { state, refresh } = usePageRead(boxesRead);
  const { state: counted } = usePartRead(edgeStatistics);

  return (
    <>
      <PaneSection>
        <StatisticsWidget state={counted} to="/statistics" />
      </PaneSection>
      <GatewaySection />
      <PaneHeader title={t("manage.boxes.title")} summary={t("manage.boxes.summary")} />
      <PaneSection>
        <Group>
          {state.kind === "failed" && (
            <StackRow last>
              <Alert variant="crit">
                <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                <AlertDescription>
                  <p>{t("manage.boxes.failed", { message: state.message })}</p>
                  <Button size="sm" variant="secondary" className="mt-2" onClick={refresh}>
                    {t("manage.boxes.retry")}
                  </Button>
                </AlertDescription>
              </Alert>
            </StackRow>
          )}
          {state.kind === "ready" && state.boxes.length === 0 && (
            <StackRow last>
              <p className="text-[13px] text-muted">{t("manage.boxes.empty")}</p>
            </StackRow>
          )}
          {state.kind === "ready" &&
            state.boxes.map((box, index) => (
              <BoxRow key={box.id} box={box} last={index === state.boxes.length - 1} />
            ))}
        </Group>
      </PaneSection>
    </>
  );
}
