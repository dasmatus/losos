/* The chat side of a document comment. These are lososd's routes
 * (backend/src/http.rs), not LosOS Cloud's /cloud/api, so they use the
 * same-origin session like the rest of the admin page. */

export interface OfficeRoom {
  room: string;
  name: string;
}

export interface OfficeComment {
  room: string;
  eventId: string;
  permalink: string;
}

async function post<T>(path: string, body: unknown): Promise<T> {
  const res = await fetch(path, {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  const data = (await res.json().catch(() => ({}))) as T & { error?: string };
  if (!res.ok) throw new Error(data.error ?? `${res.status} ${res.statusText}`);
  return data;
}

/** The document's room, made on the first call and reused afterwards. */
export function officeRoom(fileId: number): Promise<OfficeRoom> {
  return post<OfficeRoom>("/api/chat/office-room", { fileId });
}

/** Post the custom event immediately; the page marks the sentence only
 *  after this resolves, so a failed post leaves no orphan mark behind. */
export function postOfficeComment(input: {
  fileId: number;
  anchor: string;
  quote: string;
  /** What the person wrote about the quote. */
  text: string;
  author: string;
}): Promise<OfficeComment> {
  return post<OfficeComment>("/api/chat/office-comment", input);
}

/** Follow a share grant, revocation or permission change. Chat may be off,
 *  or no room may exist for this file yet, either of which is fine. */
export async function syncOfficeRooms(): Promise<void> {
  try {
    await fetch("/api/chat/office-room/sync", {
      method: "POST",
      credentials: "same-origin",
    });
  } catch {
    /* The share itself still went through. */
  }
}
