/* Made by scripts/graph.ts from backend/graphql/chat.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { AskSessionInput, ChatPeople, ChatRepoRoomInput, ChatRoom, ChatSharedRooms, ChatStatus, OfficeCommentInput, OfficeCommentPosted, OfficeRoom, OfficeRoomInput, OfficeSync, OpenidToken, Session } from "./chat-types";

/** Whether the box runs LosOS Chat and whether it answers. */
export function chatStatus<T = ChatStatus>(options: AskOptions = {}): Promise<T> {
  return box.ask("chatStatus", "query chatStatus { chatStatus { available reason serverName federation gifs { giphy { key rating } tenor } } }", {}, options);
}

/** Everyone on the box who can use LosOS Chat, with their chat addresses. */
export function chatPeople<T = ChatPeople>(options: AskOptions = {}): Promise<T> {
  return box.ask("chatPeople", "query chatPeople { chatPeople { people { userId displayName } } }", {}, options);
}

/** The chat rooms the person shares with someone else on the box, and when that someone last wrote in each. No message text. */
export function chatSharedRooms<T = ChatSharedRooms>(given: { with: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("chatSharedRooms", "query chatSharedRooms($with: String!) { chatSharedRooms(with: $with) { rooms { id name direct at said } } }", given, options);
}

/** Signs a chat device in. */
export function chatSession<T = Session>(given: { input: AskSessionInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("chatSession", "mutation chatSession($input: AskSessionInput!) { chatSession(input: $input) { userId accessToken deviceId homeserver } }", given, options);
}

/** Makes a Matrix OpenID token. */
export function chatOpenid<T = OpenidToken>(options: AskOptions = {}): Promise<T> {
  return box.ask("chatOpenid", "mutation chatOpenid { chatOpenid { access_token token_type matrix_server_name expires_in user_id display_name } }", {}, options);
}

/** Give a LosOS Repos repository its chat room, or get the one it has. */
export function chatRepoRoom<T = ChatRoom>(given: { input: ChatRepoRoomInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("chatRepoRoom", "mutation chatRepoRoom($input: ChatRepoRoomInput!) { chatRepoRoom(input: $input) { room } }", given, options);
}

/** The chat room of a LosOS Office document, made if it has none yet. */
export function chatOfficeRoom<T = OfficeRoom>(given: { input: OfficeRoomInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("chatOfficeRoom", "mutation chatOfficeRoom($input: OfficeRoomInput!) { chatOfficeRoom(input: $input) { room name } }", given, options);
}

/** Bring every document room's members in step with who may open the document. */
export function chatOfficeRoomsSync<T = OfficeSync>(options: AskOptions = {}): Promise<T> {
  return box.ask("chatOfficeRoomsSync", "mutation chatOfficeRoomsSync { chatOfficeRoomsSync { synced } }", {}, options);
}

/** Comment on a marked sentence of a LosOS Office document, in the document's room. */
export function chatOfficeComment<T = OfficeCommentPosted>(given: { input: OfficeCommentInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("chatOfficeComment", "mutation chatOfficeComment($input: OfficeCommentInput!) { chatOfficeComment(input: $input) { room eventId permalink } }", given, options);
}
