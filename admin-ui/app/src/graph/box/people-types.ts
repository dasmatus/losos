/* Made by scripts/graph.ts from backend/graphql/people.graphql: change that. */

import type { AgeMark } from "./pictures-types";

export interface People {
  /** False on a box whose sign-in runs elsewhere; `people` is empty then. */
  standalone: boolean;
  /** The caller's own name, null for the spare key. */
  you: string | null;
  /** The parts of the box a person can be given one by one. */
  sections: string[];
  /** LosOS Login's rules. */
  rules: LoginRules;
  /** Roles saved under a name. */
  roles: CustomRole[];
  people: PersonEntry[];
}

export interface LoginRules {
  twoFactor: boolean;
  /** A password runs out this many days after it was set; 0 never. */
  passwordDays: number;
}

export interface CustomRole {
  id: string;
  name: string;
  /** Section names, without the `losos-` prefix. */
  sections: string[];
}

export interface PersonEntry {
  name: string;
  displayName: string;
  email: string;
  /** losos-admins, losos-viewers, losos-<section>, and losos-owner for the person who claimed the box. */
  groups: string[];
  disabled: boolean;
  /** Has an authenticator app or a passkey on LosOS Login. */
  twoFactor: boolean | null;
  /** When their password was last set, in seconds since 1970. */
  passwordSetAt: number | null;
  /** What the rules hold them to their own account for. */
  locked: string[] | null;
  /** Their profile picture, banner and colour (`GET /api/profiles` has the rest). */
  picture: string | null;
  banner: string | null;
  accent: string | null;
  role: string | null;
  roleName: string | null;
  muted: Hold | null;
  suspended: Hold | null;
  /** Marked as an adult or a child (`GET /api/pictures`), or null. */
  age: AgeMark | null;
}

export interface Hold {
  at: number;
  by: string;
  /** When it ends by itself, in seconds since 1970; null until lifted. */
  until: number | null;
  reason: string;
}

export interface PostPerson {
  name: string;
}

export interface NewPersonInput {
  name: string;
  displayName?: string | null;
  password: string;
  groups: string[];
}

export interface VouchedPerson {
  name: string;
  issuer: string;
  groups: string[];
  sequence: number;
}

export interface VouchInput {
  /** The signed assertion, JSON in a string. */
  assertion: string;
}

export interface PersonAccess {
  name: string;
  groups: string[];
}

export interface PersonAccessInput {
  name: string;
  groups: string[];
}

export interface PostPersonPassword {
  name: string;
  changed: boolean;
}

export interface PostPersonPasswordInput {
  name: string;
  password: string;
}

export interface PersonRemove {
  name: string;
  removed: boolean;
}

export interface PersonRemoveInput {
  name: string;
}

export interface PersonAge {
  name: string;
  age: AgeMark | null;
}

export interface PersonAgeInput {
  name: string;
  /** adult or child; send null to clear the mark, since leaving it out is refused. */
  age?: string | null;
}

export interface RoleSave {
  id: string;
  roles: CustomRole[];
}

export interface RoleSaveInput {
  id?: string | null;
  name: string;
  sections: string[];
}

export interface RoleRemove {
  roles: CustomRole[];
}

export interface RoleRemoveInput {
  id: string;
}
