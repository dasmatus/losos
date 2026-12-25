/* Made by scripts/graph.ts from backend/graphql/mail-keys.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { GetMailKey, MailFindKeys, MailKeyForget, PutMailKey, PutMailKeyInput } from "./mail-keys-types";

/** The person's own mail key, the private half locked. */
export function mailKey<T = GetMailKey>(options: AskOptions = {}): Promise<T> {
  return box.ask("mailKey", "query mailKey { mailKey { key { fingerprint userIds created publicKey lockedKey sealed wkd } } }", {}, options);
}

/** The keys mail to an address can be encrypted with, best first. */
export function mailFindKeys<T = MailFindKeys>(given: { email: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailFindKeys", "query mailFindKeys($email: String!) { mailFindKeys(email: $email) { email keys { source fingerprint userIds created publicKey } } }", given, options);
}

/** Sets the person's own mail key. */
export function mailKeySet<T = PutMailKey>(given: { input: PutMailKeyInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("mailKeySet", "mutation mailKeySet($input: PutMailKeyInput!) { mailKeySet(input: $input) { key { fingerprint userIds created publicKey lockedKey sealed wkd } } }", given, options);
}

/** Forget the person's encryption key and unpublish it. */
export function mailKeyForget<T = MailKeyForget>(options: AskOptions = {}): Promise<T> {
  return box.ask("mailKeyForget", "mutation mailKeyForget { mailKeyForget { key { fingerprint userIds created publicKey lockedKey sealed wkd } } }", {}, options);
}
