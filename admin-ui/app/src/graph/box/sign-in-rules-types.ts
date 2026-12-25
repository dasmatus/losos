/* Made by scripts/graph.ts from backend/graphql/sign-in-rules.graphql: change that. */

export interface LoginRulesInput {
  /** Off when left out: send both, since each save replaces the two. */
  twoFactor?: boolean | null;
  /** A password runs out this many days after it was set; 0 never. */
  passwordDays?: number | null;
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
  kind: string;
  min?: number | null;
  of?: string | null;
  any?: string[] | null;
  times?: number | null;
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
