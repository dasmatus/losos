/* Made by scripts/graph.ts from backend/src/calls/calls.graphql: change that. */

export interface Calls {
  ready: boolean;
}

export interface StartCallInput {
  /** The Matrix id of the room, which you are in. */
  room: string;
  /** Your own Matrix access token. The homeserver is asked with it who is in the room, and it is not kept. */
  token: string;
  video: boolean;
}

export interface StartedCall {
  call: string;
  /** Whether this started it. The room was already in a call when not. */
  created: boolean;
}

export interface DeclineCallInput {
  call: string;
}

export interface DeclinedCall {
  call: string;
}

export interface InviteGuestInput {
  call: string;
  /** Your own number in the call. */
  pid: number;
}

export interface GuestLink {
  /** The link, without the call's guest secret, which only the browsers know. */
  url: string;
}
