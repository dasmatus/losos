/* Made by scripts/graph.ts from edge/graph/graphql-manage/admins.graphql: change that. */

export interface GatewayAdmins {
  /** Who is asking; nothing for the holder of the manage key. */
  you: string | null;
  admins: GatewayAdmin[];
  /** The boxes that can vouch for an admin now. */
  boxes: VouchingBox[];
}

export interface VouchingBox {
  id: string;
  /** Its name on the local network, without `.local`. */
  name: string;
}

export interface BoxApproval {
  /** The page on the box that asks. */
  url: string;
}

export interface GatewayAdmin {
  name: string;
  /** Whether they have set up an authenticator app. */
  secondFactor: boolean;
  /** Seconds since 1970. */
  addedAt: number;
  /** The admin who added them, or `manage-key`. */
  addedBy: string;
  /** The id of the box they can sign in through. */
  box: string | null;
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

export interface AdminBoxInput {
  /** The box's id, one of `boxes`. */
  id: string;
}
