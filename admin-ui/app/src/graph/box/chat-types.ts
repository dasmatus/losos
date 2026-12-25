/* Made by scripts/graph.ts from backend/graphql/chat.graphql: change that. */

export interface ChatStatus {
  /** Whether the homeserver answers. */
  available: boolean;
  /** up, starting or off. */
  reason: string;
  serverName: string | null;
  /** Whether people here can write to other servers. */
  federation: boolean | null;
  gifs: ChatGifs;
}

export interface ChatGifs {
  giphy: Giphy | null;
  tenor: boolean;
}

export interface Giphy {
  /** The key the page searches with. */
  key: string;
  /** g, pg, pg-13 or r. */
  rating: string;
}

export interface Session {
  userId: string;
  accessToken: string;
  deviceId: string;
  homeserver: string;
}

export interface AskSessionInput {
  deviceName?: string | null;
  /** The device to sign in again; left out, a new one. */
  device?: string | null;
}

export interface ChatPeople {
  people: BoxPerson[];
}

export interface BoxPerson {
  userId: string;
  displayName: string;
}

export interface ChatSharedRooms {
  rooms: SharedRoom[];
}

export interface SharedRoom {
  id: string;
  name: string | null;
  direct: boolean;
  /** When the other person last wrote, in milliseconds; null for never. */
  at: number | null;
}

export interface OpenidToken {
  access_token: string;
  token_type: string;
  matrix_server_name: string;
  expires_in: number;
  user_id: string;
  display_name: string;
}

export interface ChatRoom {
  room: string;
}

export interface ChatRepoRoomInput {
  owner: string;
  repo: string;
}

export interface OfficeRoom {
  room: string;
  name: string;
}

export interface OfficeRoomInput {
  fileId: number;
}

export interface OfficeSync {
  /** How many rooms the pass brought in step. */
  synced: number;
}

export interface OfficeCommentPosted {
  room: string;
  eventId: string;
  permalink: string;
}

export interface OfficeCommentInput {
  fileId: number;
  /** The mark's id. */
  anchor: string;
  quote: string;
  text: string;
  /** The name it is signed with; left out, the person's own. */
  author?: string | null;
}
