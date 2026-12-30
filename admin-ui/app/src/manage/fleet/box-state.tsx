import { StatusDot } from "@/components/ui/badge";
import type { FleetBox } from "@/graph/manage/fleet-types";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

type Dot = "ok" | "pending" | "crit" | "warn";

function look(state: string): readonly [Dot, MessageKey] {
  if (state === "inStep") return ["ok", "fleet.state.inStep"];
  if (state === "failed") return ["crit", "fleet.state.failed"];
  if (state === "offline") return ["warn", "fleet.state.offline"];
  return ["pending", "fleet.state.waiting"];
}

/** Whether the box has the gateway's settings yet. */
export function BoxState({ box }: { box: FleetBox }) {
  const t = useT();
  const [dot, words] = look(box.state);
  return (
    <span className="inline-flex items-center gap-2 text-[13px] text-ink" data-fleet-state={box.state}>
      <StatusDot state={dot} />
      {t(words)}
    </span>
  );
}
