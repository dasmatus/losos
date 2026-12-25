/* Made by scripts/graph.ts from edge/graph/graphql-manage/gateway.graphql: change that. */

import type { GatewayClusterLink } from "./cluster-types";
import type { GatewayEdge } from "./settings-types";

export interface Gateway {
  /** The machine's host name. */
  name: string;
  /** Nothing on an edge that is no open gateway. */
  passport: GatewayPassport | null;
  /** Nothing on an edge that relays to no hub. */
  uplink: GatewayUplink | null;
  /** The boxes that enrolled here on first contact; only these can be forgotten. */
  enrolled: string[];
  /** Nothing on an edge that runs no secondary cluster. */
  cluster: GatewayClusterLink | null;
  /** The main cluster as the hub last answered. */
  main: GatewayMainRow[];
  /** The edge's own settings; nothing on an edge that is no open gateway. */
  edge: GatewayEdge | null;
}

export interface GatewayPassport {
  edgeKey: string;
  /** Whether the edge measured a settings file its owner signed. */
  claimed: boolean;
  owner: GatewayOwner | null;
}

export interface GatewayOwner {
  /** The owner's OpenPGP fingerprint. */
  fingerprint: string;
  userId: string;
}

export interface GatewayUplink {
  /** The hub, once one is set. */
  set: GatewayHub | null;
  /** How many services the uplink's tunnel carries. */
  relaying: number;
}

export interface GatewayHub {
  id: string;
  registrarUrl: string;
  tunnelEndpoint: string;
}

export interface GatewayMainRow {
  site: string;
  gateway: string;
  cluster: string | null;
  boxes: number;
  tier: string | null;
}

export interface UplinkInput {
  /** The name the hub's operator gave this edge. */
  id: string;
  token: string;
  registrarUrl: string;
  /** `host:port` */
  tunnelEndpoint: string;
}

export interface UplinkChanged {
  /** Whether an uplink is set now. */
  set: boolean;
}

export interface BoxForgotten {
  /** The id of the box. */
  forgotten: string;
}
