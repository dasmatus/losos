import * as React from "react";
import { Link } from "react-router-dom";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Spinner } from "@/components/ui/progress";
import { boxes } from "@/graph/manage/boxes";
import type { ManagedBox } from "@/graph/manage/boxes-types";
import { fleet } from "@/graph/manage/fleet";
import type { Fleet, FleetBox } from "@/graph/manage/fleet-types";
import { isAbort } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Group, PaneHeader, PaneSection, Row, RowText, StackRow } from "@/screens/settings/rows";
import { useStatistics } from "@/statistics/use-statistics";
import { StatisticsWidget } from "@/statistics/widget";
import { BoxState } from "./fleet/box-state";
import { GatewaySection } from "./gateway";
import { edgeStatistics } from "./edge-statistics";
import { Alert as AlertIcon } from "@keyline-icons/react";

type ListState =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; boxes: ManagedBox[]; fleet: FleetBox[] };

/** A box the gateway routes, one it keeps settings for, or both. */
interface Listed {
  id: string;
  routed: ManagedBox | null;
  settings: FleetBox | null;
}

function listed(state: { boxes: ManagedBox[]; fleet: FleetBox[] }): Listed[] {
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
  const [state, setState] = React.useState<ListState>({ kind: "loading" });
  const [round, setRound] = React.useState(0);

  React.useEffect(() => {
    const controller = new AbortController();
    const signal = controller.signal;
    const load = () =>
      Promise.all([boxes({ signal }), fleet<Pick<Fleet, "boxes">>({ signal })])
        .then(([routed, settings]) => setState({ kind: "ready", boxes: routed.boxes, fleet: settings.boxes }))
        .catch((error: unknown) => {
          if (isAbort(error)) return;
          setState({ kind: "failed", message: error instanceof Error ? error.message : "" });
        });
    void load();
    const timer = window.setInterval(() => void load(), 10_000);
    return () => {
      window.clearInterval(timer);
      controller.abort();
    };
  }, [round]);

  const counted = useStatistics(edgeStatistics);
  const rows = state.kind === "ready" ? listed(state) : [];

  return (
    <>
      <PaneSection>
        <StatisticsWidget state={counted} to="/statistics" />
      </PaneSection>
      <GatewaySection />
      <PaneHeader title={t("manage.boxes.title")} summary={t("manage.boxes.summary")} />
      <PaneSection>
        <Group>
          {state.kind === "loading" && (
            <StackRow last>
              <div className="flex items-center gap-2.5 text-[13px] text-ink">
                <Spinner size={16} label={t("manage.boxes.loading")} />
                {t("manage.boxes.loading")}
              </div>
            </StackRow>
          )}
          {state.kind === "failed" && (
            <StackRow last>
              <Alert variant="crit">
                <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                <AlertDescription>
                  <p>{t("manage.boxes.failed", { message: state.message })}</p>
                  <Button size="sm" variant="secondary" className="mt-2" onClick={() => setRound((n) => n + 1)}>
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

function BoxRow({ box }: { box: Listed }) {
  const t = useT();
  const { routed, settings } = box;
  const seen = (secs: number) =>
    t("manage.boxes.seen", {
      ago: secs < 60 ? t("manage.boxes.justNow") : t("manage.boxes.minutes", { count: Math.floor(secs / 60) }),
    });
  const detail = [
    routed !== null && routed.hostname !== box.id ? box.id : null,
    routed === null ? null : seen(routed.seenAgoSecs),
    settings?.state === "failed" ? settings.message : null,
  ].filter((part) => part !== null);
  return (
    <Row data-testid={`box-${box.id}`} className="max-sm:flex-col max-sm:items-start">
      <RowText title={routed?.hostname ?? box.id} detail={detail.length > 0 ? detail.join(" · ") : undefined} />
      <div className="flex shrink-0 items-center gap-3">
        {settings !== null ? (
          <>
            <BoxState box={settings} />
            <Link
              to={`/boxes/${encodeURIComponent(box.id)}`}
              className={buttonVariants({ size: "sm", variant: "secondary" })}
            >
              {t("fleet.boxOnly")}
            </Link>
          </>
        ) : (
          <Badge variant="neutral">{t(routed?.managed === true ? "fleet.state.waiting" : "manage.boxes.notManaged")}</Badge>
        )}
      </div>
    </Row>
  );
}
