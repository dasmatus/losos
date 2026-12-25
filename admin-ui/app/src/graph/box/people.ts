/* Made by scripts/graph.ts from backend/graphql/people.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { NewPersonInput, People, PersonAccess, PersonAccessInput, PersonAge, PersonAgeInput, PersonRemove, PersonRemoveInput, PostPerson, PostPersonPassword, PostPersonPasswordInput, RoleRemove, RoleRemoveInput, RoleSave, RoleSaveInput, VouchInput, VouchedPerson } from "./people-types";

/** Everyone with an account on the box, and the sections they can be given. */
export function peopleList<T = People>(options: AskOptions = {}): Promise<T> {
  return box.ask("peopleList", "query peopleList { peopleList { standalone you sections rules { twoFactor passwordDays } roles { id name sections } people { name displayName email groups disabled twoFactor passwordSetAt locked picture banner accent role roleName muted { at by until reason } suspended { at by until reason } age { age by since } } } }", {}, options);
}

/** Adds a person with their first password. */
export function personAdd<T = PostPerson>(given: { input: NewPersonInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personAdd", "mutation personAdd($input: NewPersonInput!) { personAdd(input: $input) { name } }", given, options);
}

/** Applies an assertion another box signed about a person. */
export function personVouch<T = VouchedPerson>(given: { input: VouchInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personVouch", "mutation personVouch($input: VouchInput!) { personVouch(input: $input) { name issuer groups sequence } }", given, options);
}

/** Replace someone's groups. Nobody changes their own, and the owner's stays. */
export function personAccess<T = PersonAccess>(given: { input: PersonAccessInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personAccess", "mutation personAccess($input: PersonAccessInput!) { personAccess(input: $input) { name groups } }", given, options);
}

/** Sets someone's password. */
export function personPasswordSet<T = PostPersonPassword>(given: { input: PostPersonPasswordInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personPasswordSet", "mutation personPasswordSet($input: PostPersonPasswordInput!) { personPasswordSet(input: $input) { name changed } }", given, options);
}

/** Stop someone signing in. Their files in LosOS Cloud and LosOS Repos stay. */
export function personRemove<T = PersonRemove>(given: { input: PersonRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personRemove", "mutation personRemove($input: PersonRemoveInput!) { personRemove(input: $input) { name removed } }", given, options);
}

/** Mark someone as an adult or a child, or clear the mark. */
export function personAge<T = PersonAge>(given: { input: PersonAgeInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personAge", "mutation personAge($input: PersonAgeInput!) { personAge(input: $input) { name age { age by since } } }", given, options);
}

/** Save a custom role, and move everyone who holds it to its new sections. */
export function roleSave<T = RoleSave>(given: { input: RoleSaveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("roleSave", "mutation roleSave($input: RoleSaveInput!) { roleSave(input: $input) { id roles { id name sections } } }", given, options);
}

/** Remove a custom role; its holders keep only their own account. */
export function roleRemove<T = RoleRemove>(given: { input: RoleRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("roleRemove", "mutation roleRemove($input: RoleRemoveInput!) { roleRemove(input: $input) { roles { id name sections } } }", given, options);
}
