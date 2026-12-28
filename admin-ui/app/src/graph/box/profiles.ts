/* Made by scripts/graph.ts from backend/graphql/profiles.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { AccountPageInput, AccountProfileUpdateInput, PagedProfile, PersonProfileClear, PersonProfileClearInput, Profile, Profiles } from "./profiles-types";

/** Everyone's profile on the box. */
export function profiles<T = Profiles>(options: AskOptions = {}): Promise<T> {
  return box.ask("profiles", "query profiles { profiles { people { name displayName pronouns about accent accentChosen picture banner role roleName page { accolades { emblem title note } words { title body } showcases } } } }", {}, options);
}

/** One person's profile. */
export function profileRead<T = PagedProfile>(given: { name: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("profileRead", "query profileRead($name: String!) { profileRead(name: $name) { name displayName pronouns about accent accentChosen picture banner role roleName page { accolades { emblem title note } words { title body } showcases } } }", given, options);
}

/** Change the person's own profile: pronouns, about text and accent colour. */
export function accountProfileUpdate<T = Profile>(given: { input: AccountProfileUpdateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("accountProfileUpdate", "mutation accountProfileUpdate($input: AccountProfileUpdateInput!) { accountProfileUpdate(input: $input) { name displayName pronouns about accent accentChosen picture banner role roleName page { accolades { emblem title note } words { title body } showcases } } }", given, options);
}

/** Change the person's own profile page: their accolades, their own words, and which showcases it has in what order. Each list replaces the old one. */
export function accountPageUpdate<T = PagedProfile>(given: { input: AccountPageInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("accountPageUpdate", "mutation accountPageUpdate($input: AccountPageInput!) { accountPageUpdate(input: $input) { name displayName pronouns about accent accentChosen picture banner role roleName page { accolades { emblem title note } words { title body } showcases } } }", given, options);
}

/** Take the person's own profile picture down. */
export function accountPictureRemove<T = Profile>(options: AskOptions = {}): Promise<T> {
  return box.ask("accountPictureRemove", "mutation accountPictureRemove { accountPictureRemove { name displayName pronouns about accent accentChosen picture banner role roleName page { accolades { emblem title note } words { title body } showcases } } }", {}, options);
}

/** Take the person's own profile banner down. */
export function accountBannerRemove<T = Profile>(options: AskOptions = {}): Promise<T> {
  return box.ask("accountBannerRemove", "mutation accountBannerRemove { accountBannerRemove { name displayName pronouns about accent accentChosen picture banner role roleName page { accolades { emblem title note } words { title body } showcases } } }", {}, options);
}

/** Take down a picture, a banner or the accolades someone else put up. */
export function personProfileClear<T = PersonProfileClear>(given: { input: PersonProfileClearInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("personProfileClear", "mutation personProfileClear($input: PersonProfileClearInput!) { personProfileClear(input: $input) { name kind cleared } }", given, options);
}
