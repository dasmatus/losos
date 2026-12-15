/* Where the page is in the mode: #/super-duper-secure/<kind>/<id> for a
 * conversation, #/super-duper-secure/join?link=… for an invitation. */

import * as React from "react";
import type { SuperDuperKind, SuperDuperRef, SuperDuperRoute } from "./api";

function routeHash(): string {
  return typeof window === "undefined" ? "" : window.location.hash;
}

export function parseSuperDuperHash(hash: string): SuperDuperRoute {
  if (!hash.startsWith("#")) return null;
  const path = hash.slice(1);
  if (path === "/super-duper-secure/join" || path.startsWith("/super-duper-secure/join?")) {
    const query = path.slice("/super-duper-secure/join".length + (path.includes("?") ? 1 : 0));
    const params = new URLSearchParams(query.startsWith("?") ? query.slice(1) : query);
    const link = params.get("link") ?? "";
    return { type: "join", link };
  }
  const match = /^\/super-duper-secure\/(contact|group)\/(\d+)$/.exec(path);
  if (match === null) return null;
  const kind = match[1] as SuperDuperKind;
  const id = Number(match[2]);
  if (!Number.isSafeInteger(id) || id < 0) return null;
  return { type: "conversation", kind, id };
}

export function useSuperDuperRoute(): SuperDuperRoute {
  const [hash, setHash] = React.useState(routeHash);
  React.useEffect(() => {
    const onHash = (): void => setHash(routeHash());
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);
  return React.useMemo(() => parseSuperDuperHash(hash), [hash]);
}

export function superDuperConversationHash(ref: SuperDuperRef): string {
  return `#/super-duper-secure/${ref.kind}/${ref.id}`;
}

export function superDuperJoinHash(link: string): string {
  return `#/super-duper-secure/join?link=${encodeURIComponent(link)}`;
}

export function superDuperJoinUrl(link: string): string {
  return `/chat/${superDuperJoinHash(link)}`;
}

export function openSuperDuperConversation(ref: SuperDuperRef): void {
  window.location.hash = superDuperConversationHash(ref);
}

export function openSuperDuperJoin(link: string): void {
  window.location.hash = superDuperJoinHash(link);
}
