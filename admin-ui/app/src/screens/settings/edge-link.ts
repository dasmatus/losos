import type { EdgeProxy, EdgeTier } from "@/lib/api";
import type { useT } from "@/lib/i18n-react";

/* Every link is one of three tiers (handbook in-depth/edge-federation,
 * "Three tiers"). Edges join edges in the main cluster: primary, which a box
 * never holds itself. A box joins a local edge gateway of its secondary cluster:
 * secondary. Only when no gateway of its own cluster answers does it go
 * straight to an official edge: tertiary. The first row says which one the
 * box is on now, each edge row which one that edge would be. */
export function tierWord(t: ReturnType<typeof useT>, tier: EdgeTier | null | undefined): string {
  return t(tier === "tertiary" ? "panes.mesh.tier.tertiary" : tier === "primary" ? "panes.mesh.tier.primary" : "panes.mesh.tier.secondary");
}

/** How this box stands to one edge gateway. */
export interface Standing {
  /** The box's link goes through it. */
  inUse: boolean;
  /** An administrator connected the box to it, so it sets the box's options. */
  joined: boolean;
  /** An administrator connected it, and the gateway has not taken it yet. */
  joining: boolean;
  /** The person looking is an administrator of the box. */
  admin: boolean;
}

/** Whether connecting to `edge` also joins it. The box may already use a
 *  gateway it only found; connecting is what joins it. */
export function joinable(edge: EdgeProxy, { joined, joining }: Pick<Standing, "joined" | "joining">): boolean {
  return !joined && !joining && edge.tier === "secondary" && edge.onNetwork !== false;
}

/** Whether the person can connect the box to `edge` now. */
export function connectable(edge: EdgeProxy, standing: Standing): boolean {
  return standing.admin && edge.gateway?.state !== "disabled" && (!standing.inUse || joinable(edge, standing));
}
