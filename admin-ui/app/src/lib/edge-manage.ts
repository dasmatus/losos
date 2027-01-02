/** The local edge gateway that sets this box's options, and whether it can
 *  now (backend/edge-core/src/manage.rs). */
export interface EdgeManage {
  /** The edge in use that could manage the box, or null. */
  candidate: { name: string; url: string } | null;
  /** Why none can: the box uses no edge on this network. */
  refused: "noLocalEdge" | "outsideNetwork" | "officialEdge" | null;
  /** The registrar URL of the gateway the box joined, or null. */
  managedBy: string | null;
  /** That edge is the one in use, so it manages the box now. */
  active: boolean;
  /** The gateway the box was connected to that does not manage it yet. */
  joining?: { url: string; state: JoiningState } | null;
}

/** What a box waits for on its way into a gateway. */
export type JoiningState = "waiting" | "silent" | "nameTaken" | "refused" | "managesNone";
