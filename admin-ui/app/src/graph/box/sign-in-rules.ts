/* Made by scripts/graph.ts from backend/graphql/sign-in-rules.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { LoginRules } from "./people-types";
import type { LoginRulesInput, PasswordRulesKept, PasswordRulesSetInput, PostPersonFactorsReset, PostPersonFactorsResetInput } from "./sign-in-rules-types";

/** The rules an administrator added for new passwords on this box, over the four every password keeps. */
export function passwordRules<T = PasswordRulesKept>(options: AskOptions = {}): Promise<T> {
  return box.ask("passwordRules", "query passwordRules { passwordRules { rules { label check { kind min of any times total regex } } } }", {}, options);
}

/** Set the sign-in rules for everyone: second factor required, and how many days a password lasts. Each save replaces both. */
export function peopleRules<T = LoginRules>(given: { input: LoginRulesInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("peopleRules", "mutation peopleRules($input: LoginRulesInput!) { peopleRules(input: $input) { twoFactor passwordDays } }", given, options);
}

/** Replace the box's own rules for new passwords. Needs a made-up example password that keeps them all, which is checked and not stored; never send one a person uses. Passwords already set stay. */
export function passwordRulesSet<T = PasswordRulesKept>(given: { input: PasswordRulesSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("passwordRulesSet", "mutation passwordRulesSet($input: PasswordRulesSetInput!) { passwordRulesSet(input: $input) { rules { label check { kind min of any times total regex } } } }", given, options);
}

/** Removes someone's second factor. */
export function personTwoFactorReset<T = PostPersonFactorsReset>(given: { input: PostPersonFactorsResetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personTwoFactorReset", "mutation personTwoFactorReset($input: PostPersonFactorsResetInput!) { personTwoFactorReset(input: $input) { name reset } }", given, options);
}
