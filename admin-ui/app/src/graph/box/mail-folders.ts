/* Made by scripts/graph.ts from backend/graphql/mail-folders.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { MailFilters, MailFiltersSet, MailFiltersSetInput, MailFolderCreate, MailFolderCreateInput, MailFolderRemove, MailFolderUpdate, MailFolderUpdateInput } from "./mail-folders-types";

/** The person's mail filters, in order. */
export function mailFilters<T = MailFilters>(options: AskOptions = {}): Promise<T> {
  return box.ask("mailFilters", "query mailFilters { mailFilters { filters { name enabled match conditions { field value } moveTo markRead flag } } }", {}, options);
}

/** Make a mail folder, at the top or inside another one. */
export function mailFolderCreate<T = MailFolderCreate>(given: { input: MailFolderCreateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailFolderCreate", "mutation mailFolderCreate($input: MailFolderCreateInput!) { mailFolderCreate(input: $input) { id } }", given, options);
}

/** Rename one of the person's mail folders, or move it. */
export function mailFolderUpdate<T = MailFolderUpdate>(given: { id: string; input: MailFolderUpdateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailFolderUpdate", "mutation mailFolderUpdate($id: String!, $input: MailFolderUpdateInput!) { mailFolderUpdate(id: $id, input: $input) { ok } }", given, options);
}

/** Move a folder's mail to the bin, then delete the folder. */
export function mailFolderRemove<T = MailFolderRemove>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailFolderRemove", "mutation mailFolderRemove($id: String!) { mailFolderRemove(id: $id) { moved } }", given, options);
}

/** Replace the person's mail filters with this whole list, in order. */
export function mailFiltersSet<T = MailFiltersSet>(given: { input: MailFiltersSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailFiltersSet", "mutation mailFiltersSet($input: MailFiltersSetInput!) { mailFiltersSet(input: $input) { filters { name enabled match conditions { field value } moveTo markRead flag } } }", given, options);
}
