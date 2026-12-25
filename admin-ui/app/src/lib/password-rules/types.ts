/* The rules an administrator adds for passwords, as lososd keeps them
 * (backend/src/password_rules.rs). lososd decides; the pages evaluate the
 * same rules to tick them off while a person types. */

export type CharacterClass = "lower" | "upper" | "digit" | "symbol";

export type Check =
  | { kind: "length"; min: number }
  | { kind: "count"; of: CharacterClass; min: number }
  | { kind: "contains"; any: string[]; times: number }
  | { kind: "avoids"; any: string[] }
  | { kind: "avoidsName" }
  | { kind: "digitSum"; total: number }
  | { kind: "month" }
  | { kind: "roman" }
  | { kind: "romanProduct"; total: number }
  | { kind: "element" }
  | { kind: "elementSum"; total: number }
  | { kind: "leapYear" }
  | { kind: "moonPhase" }
  | { kind: "ownLength" }
  | { kind: "primeLength" }
  | { kind: "pattern"; regex: string };

export type CheckKind = Check["kind"];

export interface Rule {
  /** The administrator's own words for it, shown in place of ours. */
  label?: string | null;
  check: Check;
}

/** Who the password is for, and when it is set (seconds since 1970). */
export interface Setting {
  name: string;
  now: number;
}
