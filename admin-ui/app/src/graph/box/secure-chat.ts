/* Made by scripts/graph.ts from backend/graphql/secure-chat.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Done, SecureChatMade, SecureChatState, SecureChats, SecureConnectInput, SecureContacts, SecureGroupInput, SecureLink, SecureMessages, SecureSendInput, SecureSent } from "./secure-chat-types";

/** Whether super duper secure messaging (SDSMM) runs for the person, and their address in it. */
export function sdsmmStatus<T = SecureChatState>(options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmStatus", "query sdsmmStatus { sdsmmStatus { on suggestions } }", {}, options);
}

/** The person's SDSMM contacts. */
export function sdsmmContacts<T = SecureContacts>(options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmContacts", "query sdsmmContacts { sdsmmContacts { contacts { id name ready } } }", {}, options);
}

/** The person's SDSMM conversations. */
export function sdsmmChats<T = SecureChats>(options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmChats", "query sdsmmChats { sdsmmChats { chats { kind id name ready } } }", {}, options);
}

/** The messages of one SDSMM conversation. */
export function sdsmmMessages<T = SecureMessages>(given: { kind: string; id: number; after?: number | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmMessages", "query sdsmmMessages($kind: String!, $id: Int!, $after: Int) { sdsmmMessages(kind: $kind, id: $id, after: $after) { messages { id at mine from text } } }", given, options);
}

/** Start an SDSMM group. */
export function sdsmmGroup<T = SecureChatMade>(given: { input: SecureGroupInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmGroup", "mutation sdsmmGroup($input: SecureGroupInput!) { sdsmmGroup(input: $input) { id link } }", given, options);
}

/** Make an SDSMM invitation link to hand to someone. */
export function sdsmmInvite<T = SecureLink>(options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmInvite", "mutation sdsmmInvite { sdsmmInvite { link } }", {}, options);
}

/** Connect to someone in SDSMM with their invitation link. */
export function sdsmmConnect<T = Done>(given: { input: SecureConnectInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmConnect", "mutation sdsmmConnect($input: SecureConnectInput!) { sdsmmConnect(input: $input) { ok } }", given, options);
}

/** Send a message in an SDSMM conversation. */
export function sdsmmSend<T = SecureSent>(given: { input: SecureSendInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("sdsmmSend", "mutation sdsmmSend($input: SecureSendInput!) { sdsmmSend(input: $input) { message { id at mine from text } } }", given, options);
}
