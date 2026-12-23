import { getContacts, saveContact, setContactPhoto, type Contact } from "@/lib/api";
import type { Met } from "./who";

/* A person in LosOS Contacts: whether they are there, and adding them with
 * one press. The book is the address books LosOS Cloud keeps, so whoever
 * is added also reaches the phone that syncs them. */

function sameMail(contact: Contact, emails: readonly string[]): boolean {
  const theirs = new Set(emails.map((email) => email.toLowerCase()));
  return (contact.emails ?? []).some((email) => theirs.has(email.value.toLowerCase()));
}

/** Their card in the reader's book, or null. */
export async function findInBook(met: Met, signal: AbortSignal): Promise<Contact | null> {
  const { contacts } = await getContacts({ signal });
  const byChat = contacts.find((contact) => met.matrixId !== undefined && contact.matrix === met.matrixId);
  return byChat ?? contacts.find((contact) => sameMail(contact, met.emails)) ?? null;
}

/** Their picture goes along when it can; a card without one is still a card. */
async function withPhoto(saved: Contact, picture: string): Promise<Contact> {
  try {
    const answer = await fetch(picture, { credentials: "same-origin" });
    return answer.ok ? await setContactPhoto(saved.id, await answer.blob()) : saved;
  } catch {
    return saved;
  }
}

/** Adds them with everything the box knows: name, mail, chat and picture. */
export async function addToBook(met: Met): Promise<Contact> {
  const saved = await saveContact(null, {
    name: met.profile.displayName.trim() || met.profile.name,
    emails: met.emails.map((value) => ({ value, label: "" })),
    ...(met.matrixId === undefined ? {} : { matrix: met.matrixId }),
  });
  const picture = met.profile.picture ?? null;
  return picture === null ? saved : withPhoto(saved, picture);
}
