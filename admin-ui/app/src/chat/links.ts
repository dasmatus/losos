import type { MatrixClient } from "matrix-js-sdk";

/** Links other screens make into chat. Contacts, Mail and Cloud send a
 *  person as `/chat/?with=<name>`, either a whole Matrix ID or a box
 *  sign-in name, since a page outside chat does not know the server name.
 *  LosOS Cloud's share sheet sends `?share=<path>…&text=…` (chat/cloud.tsx). */

/** The characters a Matrix user ID's localpart may hold. */
const LOCALPART = /^[a-z0-9._=\-/+]+$/;

/** The Matrix ID `raw` names on `server`, or null when it names nobody. */
export function withUserId(raw: string | null, server: string): string | null {
  if (raw === null) return null;
  const value = raw.trim();
  // `@tag-<slug>` without a server name (from the palette) resolves on
  // this box's homeserver, so starting a chat with an assistant works.
  const slugForm = value.match(/^@tag-([a-z0-9-]+)$/);
  if (slugForm !== null) return `@tag-${slugForm[1]}:${server}`;
  if (value.startsWith("@")) {
    const colon = value.indexOf(":");
    if (colon < 2 || colon === value.length - 1) return null;
    return LOCALPART.test(value.slice(1, colon)) && !/\s/.test(value.slice(colon + 1)) ? value : null;
  }
  return LOCALPART.test(value) ? `@${value}:${server}` : null;
}

/** `href` without the parameters chat acts on (`with`, `share`, `text`,
 *  `join`, `via`), so a reload does not do it again. The others (a call's
 *  `call`) stay for whoever reads them next. */
export function withoutLink(href: string): string {
  const url = new URL(href);
  for (const key of ["with", "dm", "share", "text", "join", "via"]) url.searchParams.delete(key);
  return `${url.pathname}${url.search}${url.hash}`;
}

/** `&call=voice|video` beside `with` asks for a call in that direct chat:
 *  true for video, false for voice, null when the link asks for none. */
export function linkedCall(search: string): boolean | null {
  const kind = new URLSearchParams(search).get("call");
  return kind === "video" ? true : kind === "voice" ? false : null;
}

/** `path` (a path with its query and hash) without `call`, so a reload
 *  does not ring the person again. */
export function withoutCall(path: string): string {
  const url = new URL(path, "http://box.invalid");
  url.searchParams.delete("call");
  return `${url.pathname}${url.search}${url.hash}`;
}

/** `?join=<room ID>&via=<server>`, from a LosOS Repos repository's page: the
 *  room to open, joined first, over the server that has it. */
export function linkedRoom(search: string): { room: string; via: string[] } | null {
  const q = new URLSearchParams(search);
  const room = q.get("join");
  if (room === null || !/^![^:\s]+(:\S+)?$/.test(room)) return null;
  const via = q.get("via");
  // From room version 12 an id names no server to join it over.
  const named = via !== null && via !== "" ? via : room.split(":").slice(1).join(":");
  return { room, via: named === "" ? [] : [named] };
}

/** Opens the room a `?join=` link names: at once when already in it, else
 *  once joined through the servers the link lists. */
export function joinLinkedRoom(client: MatrixClient, joining: { room: string; via: string[] }, open: (roomId: string) => void, fail: (error: unknown) => void): void {
  const there = client.getRoom(joining.room);
  if (there !== null && there.getMyMembership() === "join") return open(joining.room);
  client.joinRoom(joining.room, { viaServers: joining.via }).then((room) => open(room.roomId)).catch(fail);
}
