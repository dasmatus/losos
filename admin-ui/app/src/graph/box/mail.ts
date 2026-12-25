/* Made by scripts/graph.ts from backend/graphql/mail.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { MailChangeInput, MailDraftInput, MailHome, MailMessage, MailMessageRemove, MailMessageUpdate, MailPage, MailSend, MailWith } from "./mail-types";

/** The person's address and folders in LosOS Mail, and the people on this box to write to. */
export function mailListFolders<T = MailHome>(options: AskOptions = {}): Promise<T> {
  return box.ask("mailListFolders", "query mailListFolders { mailListFolders { address name mailboxes { id name role parentId total unread } people { name displayName address } } }", {}, options);
}

/** A message's HTML, as text: a page shows it only in a sandboxed frame. */
export function mailReadHtml<T = string>(given: { id: string; pictures?: string | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailReadHtml", "query mailReadHtml($id: String!, $pictures: String) { mailReadHtml(id: $id, pictures: $pictures) }", given, options);
}

/** The whole message as it arrived, headers included. */
export function mailReadRaw<T = string>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailReadRaw", "query mailReadRaw($id: String!) { mailReadRaw(id: $id) }", given, options);
}

/** A page of one mail folder, newest first, optionally only what matches the words. Nothing is marked read. */
export function mailSearch<T = MailPage>(given: { mailbox: string; q?: string | null; position?: number | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailSearch", "query mailSearch($mailbox: String!, $q: String, $position: Int) { mailSearch(mailbox: $mailbox, q: $q, position: $position) { messages { id threadId subject from { name email } to { name email } receivedAt preview seen flagged hasAttachment pgp } position total } }", given, options);
}

/** The newest mail between the person and one other, from every folder but the bin, junk and drafts. */
export function mailWith<T = MailWith>(given: { person?: string | null; address?: string | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("mailWith", "query mailWith($person: String, $address: String) { mailWith(person: $person, address: $address) { address messages { id threadId subject from { name email } to { name email } receivedAt preview seen flagged hasAttachment pgp } } }", given, options);
}

/** One message with its text. A message opened by an AI tool stays unread. */
export function mailRead<T = MailMessage>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailRead", "query mailRead($id: String!) { mailRead(id: $id) { cc { name email } replyTo { name email } mailboxIds text hasHtml attachments { blobId name type size } id threadId subject from { name email } to { name email } receivedAt preview seen flagged hasAttachment pgp } }", given, options);
}

/** Send a mail from the person's own address. */
export function mailSend<T = MailSend>(given: { input: MailDraftInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailSend", "mutation mailSend($input: MailDraftInput!) { mailSend(input: $input) { ok } }", given, options);
}

/** Mark a message read or flagged, or move it to another folder. */
export function mailMessageUpdate<T = MailMessageUpdate>(given: { id: string; input: MailChangeInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailMessageUpdate", "mutation mailMessageUpdate($id: String!, $input: MailChangeInput!) { mailMessageUpdate(id: $id, input: $input) { ok } }", given, options);
}

/** Move a message to the bin, or out of the bin for good. */
export function mailMessageRemove<T = MailMessageRemove>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailMessageRemove", "mutation mailMessageRemove($id: String!) { mailMessageRemove(id: $id) { ok } }", given, options);
}
