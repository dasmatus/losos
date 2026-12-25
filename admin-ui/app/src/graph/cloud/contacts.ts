/* Made by scripts/graph.ts from backend/graphql-cloud/contacts.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { Contact, ContactInput, ContactMatches, ContactRemoved, ContactTagsInput, Contacts } from "./contacts-types";

/** The person's contacts in every address book, by name. */
export function contacts<T = Contacts>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("contacts", "query contacts { contacts { contacts { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } } }", {}, options);
}

/** One contact. */
export function contact<T = Contact>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contact", "query contact($id: String!) { contact(id: $id) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}

/** The contacts a picker offers for `q`: `want` is any, email, matrix, mesh or box. */
export function contactMatches<T = ContactMatches>(given: { q: string; want?: string | null }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactMatches", "query contactMatches($q: String!, $want: String) { contactMatches(q: $q, want: $want) { matches { rank key source name picture emails matrixId meshAddress contactId } knownMatrixIds } }", given, options);
}

/** Adds a contact. */
export function contactCreate<T = Contact>(given: { input: ContactInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactCreate", "mutation contactCreate($input: ContactInput!) { contactCreate(input: $input) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}

/** Replaces a contact's fields. The photo stays. */
export function contactUpdate<T = Contact>(given: { id: string; input: ContactInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactUpdate", "mutation contactUpdate($id: String!, $input: ContactInput!) { contactUpdate(id: $id, input: $input) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}

/** Deletes a contact. */
export function contactRemove<T = ContactRemoved>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactRemove", "mutation contactRemove($id: String!) { contactRemove(id: $id) { removed } }", given, options);
}

/** Adds tags to a contact. */
export function contactTagsAdd<T = Contact>(given: { id: string; input: ContactTagsInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactTagsAdd", "mutation contactTagsAdd($id: String!, $input: ContactTagsInput!) { contactTagsAdd(id: $id, input: $input) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}

/** Replaces a contact's tags. */
export function contactTagsSet<T = Contact>(given: { id: string; input: ContactTagsInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactTagsSet", "mutation contactTagsSet($id: String!, $input: ContactTagsInput!) { contactTagsSet(id: $id, input: $input) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}

/** Takes tags off a contact. */
export function contactTagsRemove<T = Contact>(given: { id: string; input: ContactTagsInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactTagsRemove", "mutation contactTagsRemove($id: String!, $input: ContactTagsInput!) { contactTagsRemove(id: $id, input: $input) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}

/** Takes a contact's photo away. */
export function contactPhotoRemove<T = Contact>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("contactPhotoRemove", "mutation contactPhotoRemove($id: String!) { contactPhotoRemove(id: $id) { id name n { family given additional prefix suffix } nickname org title emails { value label } phones { value label } addresses { street locality region code country label } urls { value label } tags birthday note matrix mesh uid book photo updated } }", given, options);
}
