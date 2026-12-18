import * as React from "react";
import { ClientEvent, type MatrixClient } from "matrix-js-sdk";
import { sendContent } from "./model";

/* The Overview's quick message: `/chat/?with=<person>&text=…` with no
 * `share` sends `text` into the direct chat with that person, once the
 * room has synced, so the client knows the room is encrypted before the
 * message leaves (a room this page made a moment ago is not known yet). */

/** The text a quick-message link carries, or null when it carries none. */
export function quickText(search: URLSearchParams): string | null {
  if (!search.has("with") && !search.has("dm")) return null;
  if (search.getAll("share").some((p) => p.trim() !== "")) return null;
  const text = (search.get("text") ?? "").trim();
  return text === "" ? null : text.slice(0, 4000);
}

/** Hand it a room and a text; it is sent once that room is joined. */
export function useQuickSend(client: MatrixClient, failed: (error: unknown) => void): (room: string, text: string) => void {
  const waiting = React.useRef<{ room: string; text: string } | null>(null);
  const [asked, setAsked] = React.useState(0);
  const onError = React.useRef(failed);
  onError.current = failed;
  React.useEffect(() => {
    const flush = (): void => {
      const want = waiting.current;
      if (want === null) return;
      const room = client.getRoom(want.room);
      if (room === null || room.getMyMembership() !== "join") return;
      waiting.current = null;
      sendContent(client, want.room, { msgtype: "m.text", body: want.text }).catch((error: unknown) => onError.current(error));
    };
    flush();
    client.on(ClientEvent.Sync, flush);
    client.on(ClientEvent.Room, flush);
    return () => {
      client.off(ClientEvent.Sync, flush);
      client.off(ClientEvent.Room, flush);
    };
  }, [client, asked]);
  return React.useCallback((room: string, text: string) => {
    waiting.current = { room, text };
    setAsked((n) => n + 1);
  }, []);
}
