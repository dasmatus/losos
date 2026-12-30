/* Made by scripts/graph.ts from backend/graphql/account.graphql: change that. */

export interface Me {
  /** The sign-in name, or null for the spare key. */
  name: string | null;
  displayName: string | null;
  /** Their profile picture (`/api/profiles/<name>/picture?v=N`), null for none and for the spare key. */
  picture: string | null;
  /** Their banner (`/api/profiles/<name>/banner?v=N`), the same way. */
  banner: string | null;
  /** Their colour, one of ACCENTS. */
  accent: string | null;
  /** Whether they picked it, rather than having the one their name gives them. Null for the spare key. */
  accentChosen: boolean | null;
  groups: string[];
  /** In losos-admins, or the spare key: every pane is theirs. */
  admin: boolean;
  spareKey: boolean;
  /** The LosOS companion asks as this person; it reads and does what they granted. */
  companion: boolean | null;
  /** The edge that manages this box asks. Null for anyone else. */
  edge: boolean | null;
  /** The sections of backend/sections.json this person can use. */
  sections: string[];
  /** Whether this box signs people in itself. Only then is there a Users pane. */
  standalone: boolean;
  /** The local edge gateway this box joined, which sets its options; null while it joined none. */
  managedBy: BoxGateway | null;
  /** What LosOS Login's rules hold this person to their own account for: twoFactor, password. Null for the spare key. */
  locked: string[] | null;
  /** The apps live on this box now, such as mail, chat, ci or cloud. Null for the spare key. */
  shared: string[] | null;
  /** Their role; null for a managing edge. */
  role: string | null;
  /** The custom role they hold, by its name. */
  roleName: string | null;
  /** Reports waiting for a moderator, for someone who can act on them. */
  reports: number | null;
}

export interface BoxGateway {
  /** Its registrar URL. */
  url: string;
  /** The name it gave when it last answered. */
  name: string | null;
}

export interface SetPassword {
  /** The person whose password changed, when a person changed their own. */
  name: string | null;
  /** The box account that changed, when the spare key set the owner's. */
  user: string | null;
  /** False only on a box with no owner yet. A failure is an error reply. */
  changed: boolean;
}

export interface PostSetPasswordInput {
  password: string;
  /** For the spare key: the box account. Left out, the owner's. */
  user?: string | null;
}

export interface WindowsShare {
  on: boolean;
  /** Windows takes the caller's LosOS password now. */
  ready: boolean | null;
  /** Closed to the caller however often the box sees their password: they sign in with a second step, or a rule holds their account. */
  held: boolean | null;
  /** The share's name under `//<host>/`. */
  share: string | null;
  host: string | null;
}

export interface PostWindowsShareInput {
  password: string;
}

export interface Account {
  name: string;
  displayName: string;
  email: string;
  factors: AccountFactors;
  /** Seconds since 1970. */
  passwordSetAt: number;
  /** When the password runs out, or null when it does not. */
  passwordExpiresAt: number | null;
  rules: LoginRulesHeld;
  locked: string[];
}

export interface AccountFactors {
  app: boolean;
  passkeys: string[];
}

export interface LoginRulesHeld {
  twoFactor: boolean;
  /** A password runs out this many days after it was set; 0 never. */
  passwordDays: number;
}

export interface AccountUpdate {
  name: string;
  displayName: string;
}

export interface AccountUpdateInput {
  displayName: string;
}
