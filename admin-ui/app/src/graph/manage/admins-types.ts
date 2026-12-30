/* Made by scripts/graph.ts from edge/graph/graphql-manage/admins.graphql: change that. */

export interface GatewayAdmins {
  /** Who is asking; nothing for the holder of the manage key. */
  you: string | null;
  admins: GatewayAdmin[];
}

export interface GatewayAdmin {
  name: string;
  /** Whether they have set up an authenticator app. */
  secondFactor: boolean;
  /** Seconds since 1970. */
  addedAt: number;
  /** The admin who added them, or `manage-key`. */
  addedBy: string;
}

export interface AdminAddInput {
  name: string;
  password: string;
}

export interface AdminPasswordInput {
  password: string;
  /** They set up an authenticator app again at the next sign-in. */
  forgetApp?: boolean | null;
}
