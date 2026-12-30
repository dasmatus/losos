import type { Accent, LoginReason, Role } from "@/lib/api";

/** The local edge gateway the box joined. */
export interface JoinedGateway {
  /** Its registrar URL. */
  url: string;
  /** The name it gave when it last answered. */
  name?: string | null;
}

/* People sign in at /auth/, LosOS Login's page on this box (modules/identity.nix),
 * and its session cookie rides on every /api/ request after that; nginx asks
 * LosOS Login about each one and lososd knows the person by name. The page holds
 * no secret for it, only what GET /api/me said. The spare key is the other
 * way in, kept in sessionStorage as before, and lososd answers /api/me for
 * it too (`spareKey: true`). */
export interface Me {
  /** The sign-in name, or null for the spare key. */
  name: string | null;
  displayName: string | null;
  /** Their profile picture (`/api/profiles/<name>/picture?v=N`), null for
   *  none, missing for the spare key or an older lososd. */
  picture?: string | null;
  /** Their banner (`/api/profiles/<name>/banner?v=N`), the same way. */
  banner?: string | null;
  /** Their colour, one of ACCENTS. */
  accent?: Accent | null;
  /** Whether they picked it (Your account › Profile) rather than having the
   *  one their name gives them. Only a picked colour becomes their accent
   *  (lib/person-accent.ts). Missing on an older lososd. */
  accentChosen?: boolean | null;
  groups: string[] | null;
  /** In losos-admins, or the spare key: every pane is theirs. */
  admin: boolean | null;
  spareKey: boolean | null;
  /** The sections of backend/sections.json this person can use. */
  sections: string[] | null;
  /** Whether this box signs people in itself. Only then is there a Users
   *  pane: a box whose sign-in runs elsewhere has nobody to add here.
   *  Missing on a box whose lososd predates the field. */
  standalone?: boolean | null;
  /** The local edge gateway this box joined, which sets its options
   *  (lib/managed.ts); null or missing while it joined none. */
  managedBy?: JoinedGateway | null;
  /** What LosOS Login's rules hold this person to their own account for
   *  (backend/src/login.rs). Empty or missing: nothing. */
  locked?: LoginReason[] | null;
  /** The apps live on this box now ("mail", "chat", "ci", "cloud"): mail
   *  and Mesh CI run only while the box shares its storage, chat wherever
   *  it is on, and their menu entries are drawn only when listed here. */
  shared?: string[] | null;
  /** Their role (backend/src/roles.rs); missing on an older lososd. */
  role?: Role | null;
  /** The custom role they hold, by its name. */
  roleName?: string | null;
  /** Reports waiting for a moderator, for someone who can act on them. */
  reports?: number | null;
}
