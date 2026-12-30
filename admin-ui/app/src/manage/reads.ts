/* What the edge's manage page reads before it draws (src/kept/): the edge's
 * own answers, and through its relay those of one box. */
import { admins } from "@/graph/manage/admins";
import type { GatewayAdmins } from "@/graph/manage/admins-types";
import { boxes, statistics } from "@/graph/manage/boxes";
import type { ManagedBox } from "@/graph/manage/boxes-types";
import { fleet } from "@/graph/manage/fleet";
import type { Fleet, FleetBox } from "@/graph/manage/fleet-types";
import { gateway } from "@/graph/manage/gateway";
import type { Gateway } from "@/graph/manage/gateway-types";
import { failed, pageRead, type Failed } from "@/screens/settings/box-read";
import { statisticsRead } from "@/statistics/use-statistics";

export enum Pace {
  /** How far each box is changes by itself; keep the page current. */
  Boxes = 10_000,
}

export type BoxesState = Failed | { kind: "ready"; boxes: ManagedBox[]; fleet: FleetBox[] };

export const boxesRead = pageRead<BoxesState>("edge boxes", {
  ask: async () => {
    const [routed, settings] = await Promise.all([boxes(), fleet<Pick<Fleet, "boxes">>()]);
    return { kind: "ready", boxes: routed.boxes, fleet: settings.boxes };
  },
  refused: failed,
  next: () => Pace.Boxes,
});

export type GatewayState = Failed | { kind: "ready"; settings: Gateway };

export const gatewayRead = pageRead<GatewayState>("edge gateway", {
  ask: async () => ({ kind: "ready", settings: await gateway() }),
  refused: (error, last) => (last?.kind === "ready" ? last : failed(error)),
});

export type AdminsState = Failed | { kind: "ready"; answer: GatewayAdmins };

export const adminsRead = pageRead<AdminsState>("edge admins", {
  ask: async () => ({ kind: "ready", answer: await admins() }),
  refused: (error, last) => (last?.kind === "ready" ? last : failed(error)),
});

/** What the edge's own Traefik counted. */
export const edgeStatistics = statisticsRead("edge statistics", () => statistics());

/** The edge's relay into the box called `id`. */
export function relayInto(id: string): string {
  return `/manage/api/boxes/${encodeURIComponent(id)}`;
}
