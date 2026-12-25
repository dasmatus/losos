/* The chat side of a document comment: lososd's own GraphQL API, not LosOS
 * Cloud's, asked with the same-origin session like the rest of the page. */

import { chatOfficeComment, chatOfficeRoom, chatOfficeRoomsSync } from "@/graph/box/chat";
import type { OfficeCommentInput, OfficeCommentPosted, OfficeRoom } from "@/graph/box/chat-types";

const session = { anonymous: true };

/** The document's room, made on the first call and reused afterwards. */
export function officeRoom(fileId: number): Promise<OfficeRoom> {
  return chatOfficeRoom({ input: { fileId } }, session);
}

/** Post the custom event immediately; the page marks the sentence only
 *  after this resolves, so a failed post leaves no orphan mark behind. */
export function postOfficeComment(input: OfficeCommentInput): Promise<OfficeCommentPosted> {
  return chatOfficeComment({ input }, session);
}

/** Follow a share grant, revocation or permission change. Chat may be off,
 *  or no room may exist for this file yet, either of which is fine. */
export async function syncOfficeRooms(): Promise<void> {
  try {
    await chatOfficeRoomsSync(session);
  } catch {
    /* The share itself still went through. */
  }
}
