/* What the edge's manage page reads before it draws (src/kept/): the edge's
 * own answers, and through its relay those of one box. */
import { boxes, statistics } from "@/graph/manage/boxes";
import type { ManagedBox } from "@/graph/manage/boxes-types";
import { gateway } from "@/graph/manage/gateway";
import type { Gateway } from "@/graph/manage/gateway-types";
import { ApiError, getSite, through, type OptionsResponse } from "@/lib/api";
import { failed, pageRead, type BoxRead, type Failed } from "@/screens/settings/box-read";
import { statisticsRead } from "@/statistics/use-statistics";

enum Pace {
  /** A box's switch arrives with its next heartbeat; keep the list current. */
  Boxes = 10_000,
}

export type BoxesState = Failed | { kind: "ready"; boxes: ManagedBox[] };

export const boxesRead = pageRead<BoxesState>("edge boxes", {
  ask: async () => ({ kind: "ready", boxes: (await boxes()).boxes }),
  refused: failed,
  next: () => Pace.Boxes,
});

export type GatewayState = Failed | { kind: "ready"; settings: Gateway };

export const gatewayRead = pageRead<GatewayState>("edge gateway", {
  ask: async () => ({ kind: "ready", settings: await gateway() }),
  refused: (error, last) => (last?.kind === "ready" ? last : failed(error)),
});

/** What the edge's own Traefik counted. */
export const edgeStatistics = statisticsRead("edge statistics", () => statistics());

/** The edge's relay into the box called `id`. */
export function relayInto(id: string): string {
  return `/manage/api/boxes/${encodeURIComponent(id)}`;
}

/** `refused`: the owner switched management off, or never on (a 403). */
export type SiteState = (Failed & { refused: boolean }) | { kind: "ready"; doc: OptionsResponse };

export const siteRead = (via: string | null): BoxRead<SiteState> => pageRead<SiteState>(`site ${via ?? ""}`, {
  ask: async () => ({ kind: "ready", doc: await through(via, () => getSite()) }),
  refused: (error, last) => {
    const refused = error instanceof ApiError && error.status === 403;
    // A box that restarts answers nothing for a moment; what is known stays.
    return last?.kind === "ready" && !refused ? last : { ...failed(error), refused };
  },
});
