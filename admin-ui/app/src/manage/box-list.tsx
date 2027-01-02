import { KeylineIcon } from "@/lib/icon";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { usePageRead, usePartRead } from "@/screens/settings/box-read";
import { Group, PaneHeader, PaneSection, StackRow } from "@/screens/settings/rows";
import { StatisticsWidget } from "@/statistics/widget";
import { Alert as AlertIcon } from "@keyline-icons/react";
import { BoxRow, type Listed } from "./box-row";
import { MeshOffer } from "./fleet/mesh-offer";
import { GatewaySection } from "./gateway";
import { boxesRead, edgeStatistics, type BoxesState } from "./reads";

function listed(state: BoxesState): Listed[] {
  if (state.kind === "failed") return [];
  const routed = state.boxes.map((box) => ({
    id: box.id,
    routed: box,
    settings: state.fleet.find((one) => one.id === box.id) ?? null,
  }));
  const gone = state.fleet.filter((one) => !state.boxes.some((box) => box.id === one.id));
  return [...routed, ...gone.map((settings) => ({ id: settings.id, routed: null, settings }))];
}

/** The boxes, and how far each is with the gateway's settings. */
export function BoxList() {
  const t = useT();
  const { state, refresh } = usePageRead(boxesRead);
  const { state: counted } = usePartRead(edgeStatistics);
  const rows = listed(state);

  return (
    <>
      <PaneSection>
        <StatisticsWidget state={counted} to="/statistics" />
      </PaneSection>
      <GatewaySection />
      <PaneHeader title={t("manage.boxes.title")} summary={t("manage.boxes.summary")} />
      <MeshOffer />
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
          {state.kind === "ready" && rows.length === 0 && (
            <StackRow last>
              <p className="text-[13px] text-ink">{t("manage.boxes.empty")}</p>
            </StackRow>
          )}
          {rows.map((box) => (
            <BoxRow key={box.id} box={box} />
          ))}
        </Group>
      </PaneSection>
    </>
  );
}
