/* Made by scripts/graph.ts from backend/graphql/sign-in-rules.graphql: change that. */

export interface LoginRulesInput {
  /** Everyone needs an authenticator app or a passkey. */
  twoFactor: boolean;
  /** A password runs out this many days after it was set: 1 to 1200, or 0 for never. */
  passwordDays: number;
}

export interface PasswordRulesKept {
  rules: Rule[];
}

export interface Rule {
  /** The administrator's own words for it, shown in place of ours. */
  label: string | null;
  check: Check;
}

export interface Check {
  kind: string;
  min: number | null;
  of: string | null;
  any: string[] | null;
  times: number | null;
  total: number | null;
  regex: string | null;
}

export interface PasswordRulesSetInput {
  rules: PasswordRulesSetRulesInput;
  /** Needed as soon as there is a rule. */
  example?: string | null;
}

export interface PasswordRulesSetRulesInput {
  rules?: RuleInput[] | null;
}

export interface RuleInput {
  /** The administrator's own words for it, shown in place of ours. */
  label?: string | null;
  check: CheckInput;
}

export interface CheckInput {
  /** length (min), count (of, min), contains (any, times), avoids (any), avoidsName, digitSum (total), month, roman, romanProduct (total), element, elementSum (total), leapYear, moonPhase, ownLength, primeLength or pattern (regex). Give the keys in brackets and no others. */
  kind: string;
  /** 1 to 128. */
  min?: number | null;
  /** lower, upper, digit or symbol. */
  of?: string | null;
  /** 1 to 50 words, letter case aside. */
  any?: string[] | null;
  /** How often the words come up in all: 1 to 128. */
  times?: number | null;
  /** 1 to 9999. */
  total?: number | null;
  regex?: string | null;
}

export interface PostPersonFactorsReset {
  name: string;
  reset: boolean;
}

export interface PostPersonFactorsResetInput {
  name: string;
}
