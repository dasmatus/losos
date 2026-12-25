/* Made by scripts/graph.ts from backend/graphql/sign-in-rules.graphql: change that. */

export interface LoginRulesInput {
  /** Everyone needs an authenticator app or a passkey. */
  twoFactor: boolean;
  /** A password runs out this many days after it was set: 1 to 1200, or 0 for never. */
  passwordDays: number;
}

export interface PasswordRulesKept {
  /** The rules in their language, empty for none. Each one is a sentence people read and a block that ends in true or false: rule "At least 16 characters" { password.len() >= 16 } */
  script: string;
}

export interface PasswordRulesSetInput {
  /** Every rule, in a language based on Rhai: rule "No name" { !password.has(name) }. A block can use password, name (the sign-in name), year and now (seconds since 1970); len(), lowercase(), uppercase(), digits() and symbols() count characters; has(words) and times(words) look for a word or a list, letter case aside; matches(regex) and find_all(regex) take a pattern. Empty removes the rules. */
  script: string;
  /** Needed as soon as there is a rule. */
  example?: string | null;
}

export interface PostPersonFactorsReset {
  name: string;
  reset: boolean;
}

export interface PostPersonFactorsResetInput {
  name: string;
}
