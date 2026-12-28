/* Made by scripts/graph.ts from backend/graphql/secure-chat.graphql: change that. */

export interface SecureChatState {
  on: boolean;
  suggestions: boolean;
}

export interface SecureContacts {
  contacts: SecureContact[];
}

export interface SecureContact {
  id: number;
  name: string;
  ready: boolean;
}

export interface SecureChats {
  chats: SecureChat[];
}

export interface SecureChat {
  /** contact or group. */
  kind: string;
  id: number;
  name: string;
  ready: boolean;
}

export interface SecureChatMade {
  id: number;
  /** What others open to join. */
  link: string;
}

export interface SecureGroupInput {
  name: string;
}

export interface SecureLink {
  link: string;
}

export interface Done {
  ok: boolean | null;
}

export interface SecureConnectInput {
  /** An invitation, address or group link. */
  link: string;
}

export interface SecureMessages {
  messages: SecureMessage[];
}

export interface SecureMessage {
  id: number;
  at: string;
  mine: boolean;
  from: string;
  text: string;
}

export interface SecureSent {
  message: SecureMessage;
}

export interface SecureSendInput {
  /** contact or group. */
  kind: string;
  id: number;
  text: string;
}
