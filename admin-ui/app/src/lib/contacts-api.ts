/* The person's contacts: LosOS Cloud's address books
 * (backend/src/cloud/contacts.rs), the same cards phones sync over CardDAV.
 * LosOS Cloud knows the caller from LosOS Login's cookie, and a page that
 * looks for them shows its own sign-in note, so no call reloads the page. */

import * as graph from "@/graph/cloud/contacts";
import type { ContactInput } from "@/graph/cloud/contacts-types";
import { call, type CallOptions, type RequestOptions } from "./api";
import type { Contact, ContactFields, ContactsImport } from "./contacts-types";
import { present } from "@/graph/present";

/** What still travels as a file's bytes. */
enum Route {
  Base = "/cloud/api/contacts",
}

const quiet = { quiet: true };

function bytes<T>(path: string, options: CallOptions): Promise<T> {
  return call<T>(`${Route.Base}${path}`, { ...options, anonymous: true });
}

/** Every address book's contacts, by name. */
export async function getContacts({ signal }: RequestOptions = {}): Promise<{ contacts: Contact[] }> {
  return present(await graph.contacts<{ contacts: Contact[] }>({ signal, quiet: true }));
}

export async function getContact(id: string): Promise<Contact> {
  return present(await graph.contact<Contact>({ id }, quiet));
}

/** The fields the box saves. The editor starts from a whole contact, and the
 *  box refuses what is not a field, like its photo's address. */
function inputOf(fields: ContactFields): ContactInput {
  const { name, n, nickname, org, title, emails, phones, addresses, urls, tags, birthday, note, matrix, mesh, uid } = fields;
  return { name, n, nickname, org, title, emails, phones, addresses, urls, tags, birthday, note, matrix, mesh, uid };
}

/** A new contact without an `id`. The photo stays as it is. */
export async function saveContact(id: string | null, fields: ContactFields): Promise<Contact> {
  const input = inputOf(fields);
  return present(await (id === null ? graph.contactCreate<Contact>({ input }, quiet) : graph.contactUpdate<Contact>({ id, input }, quiet)));
}

export function deleteContact(id: string): Promise<{ removed: string }> {
  return graph.contactRemove({ id }, quiet);
}

/** Replaces a contact's tags. */
export async function setContactTags(id: string, tags: string[]): Promise<Contact> {
  return present(await graph.contactTagsSet<Contact>({ id, input: { tags } }, quiet));
}

/** PUT /cloud/api/contacts/{id}/photo: a picture, scaled and squared by the box. */
export function setContactPhoto(id: string, picture: Blob): Promise<Contact> {
  return bytes<Contact>(`/${encodeURIComponent(id)}/photo`, {
    method: "PUT",
    contentType: picture.type || "application/octet-stream",
    body: picture,
  });
}

export async function removeContactPhoto(id: string): Promise<Contact> {
  return present(await graph.contactPhotoRemove<Contact>({ id }, quiet));
}

/** POST /cloud/api/contacts/import: a .vcf file, one card or many. */
export function importContacts(file: Blob): Promise<ContactsImport> {
  return bytes<ContactsImport>("/import", { method: "POST", contentType: "text/vcard", body: file });
}

/** Where the book, or some contacts of it, downloads as a .vcf file. */
export function contactsExportUrl(version: "3.0" | "4.0", ids?: readonly string[]): string {
  const params = new URLSearchParams({ version });
  if (ids !== undefined && ids.length > 0) params.set("ids", ids.join(","));
  return `${Route.Base}/export?${params.toString()}`;
}
