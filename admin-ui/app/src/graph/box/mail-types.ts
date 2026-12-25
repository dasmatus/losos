/* Made by scripts/graph.ts from backend/graphql/mail.graphql: change that. */

export interface MailHome {
  address: string;
  name: string;
  mailboxes: MailFolder[];
  people: MailNeighbour[];
}

export interface MailFolder {
  id: string;
  name: string;
  role: string | null;
  /** The folder it sits in; null at the top. */
  parentId: string | null;
  total: number;
  unread: number;
}

export interface MailNeighbour {
  name: string;
  displayName: string;
  address: string;
}

export interface MailSend {
  ok: boolean;
}

export interface MailDraftInput {
  to: string[];
  cc?: string[] | null;
  subject?: string | null;
  text?: string | null;
  inReplyTo?: string | null;
  /** Files the message carries, read by the page (from the computer, from LosOS Cloud, or a forwarded message's own). */
  attachments?: MailFileInput[] | null;
  /** An OpenPGP/MIME body made in the browser (src/mail/pgp.ts), sent in place of `text`. */
  pgp?: MailDraftPgpInput | null;
}

export interface MailFileInput {
  name?: string | null;
  type?: string | null;
  /** The bytes, base64. */
  data: string;
}

export interface MailDraftPgpInput {
  mime: string;
  armored?: string | null;
  part?: string | null;
  signature?: string | null;
  micalg?: string | null;
}

export interface MailPage {
  messages: MailSummary[];
  position: number;
  total: number | null;
}

export interface MailSummary {
  id: string;
  threadId: string;
  subject: string;
  from: MailAddress[];
  to: MailAddress[];
  receivedAt: string;
  preview: string;
  seen: boolean;
  flagged: boolean;
  hasAttachment: boolean;
  /** OpenPGP mail: PGP/MIME, or an armoured block in the text. */
  pgp: string | null;
}

export interface MailAddress {
  name: string | null;
  email: string;
}

export interface MailWith {
  /** The other person's address. */
  address: string;
  messages: MailSummary[];
}

export interface MailMessage {
  cc: MailAddress[];
  replyTo: MailAddress[];
  mailboxIds: string[];
  text: string;
  hasHtml: boolean;
  attachments: MailAttachment[];
  id: string;
  threadId: string;
  subject: string;
  from: MailAddress[];
  to: MailAddress[];
  receivedAt: string;
  preview: string;
  seen: boolean;
  flagged: boolean;
  hasAttachment: boolean;
  /** OpenPGP mail: PGP/MIME, or an armoured block in the text. */
  pgp: string | null;
}

export interface MailAttachment {
  blobId: string;
  name: string;
  type: string;
  size: number;
}

export interface MailMessageUpdate {
  ok: boolean;
}

export interface MailChangeInput {
  seen?: boolean | null;
  flagged?: boolean | null;
  /** The id of the folder it moves to. */
  mailbox?: string | null;
}

export interface MailMessageRemove {
  ok: boolean;
}
