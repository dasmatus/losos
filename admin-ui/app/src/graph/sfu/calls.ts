/* Made by scripts/graph.ts from backend/src/calls/calls.graphql: change that. */

import { sfu, type AskOptions } from "../sfu";
import type { Calls, DeclineCallInput, DeclinedCall, GuestLink, InviteGuestInput, StartCallInput, StartedCall } from "./calls-types";

/** Whether calls work on this box. A box without them has no such API. */
export function calls<T = Calls>(options: AskOptions = {}): Promise<T> {
  return sfu.ask("calls", "query calls { calls { ready } }", {}, options);
}

/** The room's call: a new one that rings the room, or the one already going on there. */
export function startCall<T = StartedCall>(given: { input: StartCallInput }, options: AskOptions = {}): Promise<T> {
  return sfu.ask("startCall", "mutation startCall($input: StartCallInput!) { startCall(input: $input) { call created } }", given, options);
}

/** Say no to a call. It stops ringing on every page of yours, and the people in it are told. */
export function declineCall<T = DeclinedCall>(given: { input: DeclineCallInput }, options: AskOptions = {}): Promise<T> {
  return sfu.ask("declineCall", "mutation declineCall($input: DeclineCallInput!) { declineCall(input: $input) { call } }", given, options);
}

/** A link that lets one guest without an account into the call. It takes an official edge. */
export function inviteGuest<T = GuestLink>(given: { input: InviteGuestInput }, options: AskOptions = {}): Promise<T> {
  return sfu.ask("inviteGuest", "mutation inviteGuest($input: InviteGuestInput!) { inviteGuest(input: $input) { url } }", given, options);
}
