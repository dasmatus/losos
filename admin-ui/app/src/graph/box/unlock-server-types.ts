/* Made by scripts/graph.ts from backend/graphql/unlock-server.graphql: change that. */

export interface UnlockServer {
  /** False on a box that keeps no disk key in a TPM chip. */
  available: boolean;
  /** The Tang servers given at install, which only a reinstall changes. */
  installed: string[];
  url: string | null;
  thumbprint: string | null;
  /** The box has started through the server, and the chip alone no longer opens the disk. */
  inUse: boolean;
}

export interface UnlockServerSetInput {
  /** Such as http://192.168.1.1:7500. */
  url: string;
  /** What tang-show-keys prints on the server. */
  thumbprint: string;
}
