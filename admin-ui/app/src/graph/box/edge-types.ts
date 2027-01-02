/* Made by scripts/graph.ts from backend/graphql/edge.graphql: change that. */

export interface Edge {
  /** At least one edge answered. The one bit the gate reads. */
  reachable: boolean;
  /** At least one edge is a local edge gateway (its link is secondary): its Swarm is the one a box that shares with this network joins. */
  localGateway: boolean;
  /** At least one edge is official: the bit the market gate reads. */
  official: boolean;
  /** Every edge that answered, LAN first. */
  edges: EdgeProxy[];
  /** False when the LAN could not be searched at all (systemd-resolved down, or it refused the browse). */
  lanSearched: boolean;
  /** The configured registrar URL that was tried, if any. */
  configuredUrl: string | null;
  /** Unix seconds of the scan; null before the first. */
  checkedAt: number | null;
  /** Searching / found / none, plus when the last browse finished. */
  discovery: EdgeDiscovery;
  /** The registrar URL the owner last connected to, or null when the path is chosen automatically. */
  preferredUrl: string | null;
  /** The edge this box uses, or null when none answers. */
  path: EdgePath | null;
  /** The secondary clusters in reach. */
  clusters: EdgeCluster[];
  /** The secondary cluster this box belongs to; kept while none of its gateways answers. */
  cluster: string | null;
  /** The edge a live custom domain holds this box to, or null. */
  held: string | null;
  /** The banned edge this box moved off on the last choice, or null. */
  leftBanned: string | null;
  /** Which local edge gateway manages this box. */
  manage: EdgeManage;
  /** Unix seconds when the box turned sharing off by itself because no edge answered; it turns it back on a minute after one does. Null when not paused. */
  sharingPausedAt: number | null;
  /** Whether this box ends TLS for its public names itself, so the edge only passes encrypted bytes through (modules/public-tls.nix). */
  publicTls: PublicTls;
  /** True on a box built with `losos.edgeless`: it looks for no edge, and settings only an edge can serve stay off. */
  edgeless: boolean;
}

export interface EdgeProxy {
  /** The advertised instance name, or the configured URL's host. */
  name: string;
  /** Passed every gateway check on this scan: its TPM showed a published LosOS image, its owner's signed passport and LosOS's fee addresses. Only such an edge may process trading; any edge shares storage. */
  official: boolean;
  /** The checks' outcome, when the edge showed a passport. */
  gateway: EdgeProxyGateway | null;
  /** Base URL of its registrar API. */
  url: string;
  source: string;
  /** Found on the LAN with its registrar and tunnel on this box's own networks. Only a local edge gateway there may manage the box. */
  onNetwork: boolean;
  /** Secondary for a local edge gateway, tertiary for an official edge. */
  tier: string;
  /** The secondary cluster a gateway belongs to. */
  cluster: string | null;
  /** The gateway's name in it. */
  member: string | null;
  /** The official cluster (edges behind one load balancer) an official edge sits in. */
  officialCluster: string | null;
  /** How long GET /health took, in milliseconds. */
  latencyMs: number | null;
  /** Where its tunnel server listens, `host:port`; null when this box knows no endpoint for it. */
  tunnel: string | null;
  /** What /health named as its version, when it said. */
  version: string | null;
}

export interface EdgeProxyGateway {
  /** trusted, refused or disabled; the fields below depend on it. */
  state: string;
  owner: string | null;
  fingerprint: string | null;
  image: string | null;
  /** The pin of the TLS key it signed, for a trusted one. */
  tls_key: string | null;
  code: string | null;
  reason: string | null;
  since: number | null;
}

export interface EdgeDiscovery {
  state: string;
  /** Unix seconds of the last browse; null before the first. */
  lastLookedAt: number | null;
}

export interface EdgePath {
  name: string;
  url: string;
  source: string;
  tunnel: string;
  tier: string;
  cluster: string | null;
  member: string | null;
  officialCluster: string | null;
}

export interface EdgeCluster {
  name: string;
  gateways: string[];
}

export interface EdgeManage {
  /** The edge in use that could manage the box, or null. */
  candidate: EdgeManageCandidate | null;
  /** Why none can: `noLocalEdge`, `outsideNetwork` or `officialEdge`. */
  refused: string | null;
  /** The registrar URL of the gateway this box joined, or null. */
  managedBy: string | null;
  /** That edge is the one in use, so it manages the box now. */
  active: boolean;
  /** The gateway an administrator connected the box to that does not manage it yet, or null. */
  joining: EdgeJoining | null;
}

export interface EdgeJoining {
  url: string;
  /** `waiting` for its answer, `silent`, `nameTaken`, `refused` or `managesNone`. */
  state: string;
}

export interface EdgeManageCandidate {
  name: string;
  url: string;
}

export interface PublicTls {
  /** The names this box holds its own certificate for; null while the edge still ends TLS for every name. */
  own: string[] | null;
  /** RFC 3339 time of the last look from outside, or null. */
  checkedAt: string | null;
  /** What that look found, by name: ok, unreachable or foreign. */
  seen: unknown;
}

export interface EdgeClustered {
  cluster: string | null;
  path: EdgePath | null;
}

export interface EdgeClusterInput {
  /** Send null to let the box settle anew; leaving it out is refused. */
  cluster?: string | null;
}

export interface EdgePathChosen {
  cluster: string | null;
  path: EdgePath | null;
  preferredUrl: string | null;
}

export interface EdgePathInput {
  /** Send null to forget the edge; leaving it out is refused. */
  url?: string | null;
}

export interface EdgeChanges {
  changes: EdgeChange[];
}

export interface EdgeChange {
  /** Seconds since 1970. */
  at: number;
  /** The gateway's address. */
  gateway: string;
  /** The gateway's admin, `manage-key`, or nothing when the gateway did not say. */
  by: string | null;
  /** `option` or `call`. */
  kind: string;
  /** The option, without `losos.`. */
  name: string | null;
  /** Its Nix literal; nothing for the default. */
  value: string | null;
  /** The route that was called. */
  route: string | null;
  /** ok, rejected or error. */
  outcome: string | null;
}
