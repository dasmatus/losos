/* Made by scripts/graph.ts from backend/graphql/chat.graphql: change that. */

export interface ChatStatus {
  /** Whether the homeserver answers. */
  available: boolean;
  /** up, starting or off. */
  reason: string;
  serverName: string | null;
  /** Whether people here can write to other servers. */
  federation: boolean | null;
  gifs: ChatGifs | null;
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
  deviceName: string;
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
  at: number | null;
  /** The last thing they wrote, which only Chat's own page can read. */
  said: string | null;
}

export interface OpenidToken {
  access_token: string;
  token_type: string | null;
  matrix_server_name: string | null;
  expires_in: number | null;
  user_id: string | null;
  display_name: string | null;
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
  /** What the pass changed. */
  synced: unknown;
}

export interface OfficeCommentPosted {
  room: string;
  eventId: string | null;
  permalink: string | null;
}

export interface OfficeCommentInput {
  fileId: number;
  /** The mark's id. */
  anchor: string;
  quote: string;
  text: string;
}
