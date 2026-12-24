/* Made by scripts/graph.ts from backend/graphql/account.graphql: change that. */

export interface Me {
  /** The sign-in name, or null for the spare key. */
  name: string | null;
  displayName: string | null;
  /** Their profile picture (`/api/profiles/<name>/picture?v=N`), null for none, missing for the spare key or an older lososd. */
  picture: string | null;
  /** Their banner (`/api/profiles/<name>/banner?v=N`), the same way. */
  banner: string | null;
  /** Their colour, one of ACCENTS. */
  accent: string | null;
  /** Whether they picked it (Your account › Profile) rather than having the one their name gives them. Only a picked colour becomes their accent (lib/person-accent.ts). Missing on an older lososd. */
  accentChosen: boolean | null;
  groups: string[] | null;
  /** In losos-admins, or the spare key: every pane is theirs. */
  admin: boolean | null;
  spareKey: boolean | null;
  /** The sections of backend/sections.json this person can use. */
  sections: string[] | null;
  /** Whether this box signs people in itself. Only then is there a Users pane: a box whose sign-in runs elsewhere has nobody to add here. Missing on a box whose lososd predates the field. */
  standalone: boolean | null;
  /** What LosOS Login's rules hold this person to their own account for (backend/src/login.rs). Empty or missing: nothing. */
  locked: string[] | null;
  /** The apps live on this box now ('mail', 'chat', 'ci', 'cloud'): mail and Mesh CI run only while the box shares its storage, chat wherever it is on, and their menu entries are drawn only when listed here. */
  shared: string[] | null;
  /** Their role (backend/src/roles.rs); missing on an older lososd. */
  role: string | null;
  /** The custom role they hold, by its name. */
  roleName: string | null;
  /** Reports waiting for a moderator, for someone who can act on them. */
  reports: number | null;
}

export interface SetPassword {
  /** The account that changed, echoed back. The wizard shows it: the owner has to type this name on the sign-in page and has no other way to learn it. */
  user: string;
  /** False only on a box with no owner yet. A failure is an error reply. */
  changed: boolean;
}

export interface PostSetPasswordInput {
  password: string;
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
