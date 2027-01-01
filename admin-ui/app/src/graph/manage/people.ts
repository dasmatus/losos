/* Made by scripts/graph.ts from edge/graph/graphql-manage/people.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { GatewayPeople, PasswordRulesInput, PersonAddInput, PersonAdoptInput, PersonChangeInput, RoleSaveInput, SignInRulesInput } from "./people-types";

/** The people of every box joined to this gateway, their roles and the sign-in rules. */
export function people<T = GatewayPeople>(options: AskOptions = {}): Promise<T> {
  return manage.ask("people", "query people { people { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", {}, options);
}

/** Add someone to every box. On a box that has an account by that name, that account becomes this one. */
export function personAdd<T = GatewayPeople>(given: { input: PersonAddInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("personAdd", "mutation personAdd($input: PersonAddInput!) { personAdd(input: $input) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** Change someone on every box: their access, their password, whether they are suspended, their second factors. */
export function personChange<T = GatewayPeople>(given: { name: string; input: PersonChangeInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("personChange", "mutation personChange($name: String!, $input: PersonChangeInput!) { personChange(name: $name, input: $input) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** Take someone off every box but one they own. Their files stay. */
export function personRemove<T = GatewayPeople>(given: { name: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("personRemove", "mutation personRemove($name: String!) { personRemove(name: $name) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** Put an account that one box has on every box, with its password. */
export function personAdopt<T = GatewayPeople>(given: { name: string; input: PersonAdoptInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("personAdopt", "mutation personAdopt($name: String!, $input: PersonAdoptInput!) { personAdopt(name: $name, input: $input) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** Save a custom role. Everyone who has it moves with it. */
export function roleSave<T = GatewayPeople>(given: { input: RoleSaveInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("roleSave", "mutation roleSave($input: RoleSaveInput!) { roleSave(input: $input) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** Remove a custom role. Whoever had it keeps only their own account. */
export function roleRemove<T = GatewayPeople>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("roleRemove", "mutation roleRemove($id: String!) { roleRemove(id: $id) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** The sign-in rules of every box. */
export function signInRulesSet<T = GatewayPeople>(given: { input: SignInRulesInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("signInRulesSet", "mutation signInRulesSet($input: SignInRulesInput!) { signInRulesSet(input: $input) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}

/** The rules for new passwords on every box, with a made-up password that keeps them all. */
export function passwordRulesSet<T = GatewayPeople>(given: { input: PasswordRulesInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("passwordRulesSet", "mutation passwordRulesSet($input: PasswordRulesInput!) { passwordRulesSet(input: $input) { people { name displayName groups suspended twoFactor owns } elsewhere { box name displayName owner } roles { id name sections } rules { twoFactor passwordDays passwords } sections boxes { id state message } } }", given, options);
}
