/* Where the chat page is, in the address's hash: #/room/<id> for a
 * conversation and #/room/<id>/thread/<event> for one of its threads, so a
 * reload or a shared link opens the same place again. */

import * as React from "react";

export interface ChatPlace {
  room: string | null;
  thread: string | null;
}

export type OpenPlace = (room: string | null, thread?: string | null) => void;

function decoded(part: string | undefined): string | null {
  if (part === undefined) return null;
  try {
    return decodeURIComponent(part);
  } catch {
    return null;
  }
}

export function parsePlace(hash: string): ChatPlace {
  const match = /^#\/room\/([^/]+)(?:\/thread\/([^/]+))?$/.exec(hash);
  const room = decoded(match?.[1]);
  return { room, thread: room === null ? null : decoded(match?.[2]) };
}

export function placeHash(room: string, thread: string | null = null): string {
  const at = `#/room/${encodeURIComponent(room)}`;
  return thread === null ? at : `${at}/thread/${encodeURIComponent(thread)}`;
}

export function useChatPlace(): [ChatPlace, OpenPlace] {
  const [place, setPlace] = React.useState(() => parsePlace(window.location.hash));
  React.useEffect(() => {
    const onHash = (): void => setPlace(parsePlace(window.location.hash));
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);
  const go = React.useCallback<OpenPlace>((room, thread = null) => {
    window.location.hash = room === null ? "" : placeHash(room, thread);
    setPlace({ room, thread: room === null ? null : thread });
  }, []);
  return [place, go];
}
