/* Made by scripts/graph.ts from edge/graph/graphql-manage/cluster.graphql: change that. */

export interface GatewayClusterLink {
  /** The cluster this gateway is in; nothing when it stands alone. */
  joined: GatewayCluster | null;
}

export interface GatewayCluster {
  name: string;
  /** This gateway's name in the cluster. */
  member: string;
  /** What another gateway joins with. */
  secret: string;
  /** This gateway's address, which another one joins through. */
  url: string;
  /** The gateways that answer, this one first. */
  gateways: GatewayMember[];
}

export interface GatewayMember {
  member: string;
  url: string;
}

export interface ClusterInput {
  name: string;
  /** The line the first gateway's page shows. */
  secret?: string | null;
  /** The address of a gateway already in the cluster. */
  peer?: string | null;
}

export interface GatewayClusterMade {
  name: string;
  member: string;
  secret: string;
  url: string;
}
