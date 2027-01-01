/* Where a room stands with SDSMM. Send stays locked while its
 * confidentiality notice is up: the person switches the conversation, says
 * that the text is not confidential, or takes the text out. Once switched, the room takes no more messages and its message box
 * is gone. The notices and these read the same flags, so they change together. */

import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";
import { useSuperDuperSecure } from "./api";
import { Held } from "./held";
import { readSwitched, SdsmmEvent } from "./storage";

/** Whether a room's notice is showing, as this page knows it. */
export class SendLock {
  static held(suggestions: boolean, scope: string): boolean {
    return suggestions && Held.ground(scope) !== null && readSwitched(scope) === null;
  }

  /** Whether the conversation goes on in SDSMM instead of in this room. */
  static switched(suggestions: boolean, scope: string): boolean {
    return suggestions && readSwitched(scope) !== null;
  }
}

/** Draws the caller again when a room is held, released or switched. */
export function useRoomChanges(): void {
  const [, setVersion] = React.useState(0);
  React.useEffect(() => {
    const bump = (): void => setVersion((n) => n + 1);
    window.addEventListener(SdsmmEvent.Changed, bump);
    window.addEventListener("storage", bump);
    return () => {
      window.removeEventListener(SdsmmEvent.Changed, bump);
      window.removeEventListener("storage", bump);
    };
  }, []);
}

/** One of `SendLock`'s answers for this room, read again when it changes. */
function useRoomState(client: MatrixClient, room: Room, read: (suggestions: boolean, scope: string) => boolean): boolean {
  const suggestions = useSuperDuperSecure()?.suggestions === true;
  const scope = `${client.getSafeUserId()}|${room.roomId}`;
  useRoomChanges();
  return read(suggestions, scope);
}

/** True while the notice is up in this room, so the composer cannot send. */
export function useSendLocked(client: MatrixClient, room: Room): boolean {
  return useRoomState(client, room, SendLock.held);
}

/** True once this room was switched to SDSMM, so it has no composer. */
export function useSwitchedToSdsmm(client: MatrixClient, room: Room): boolean {
  return useRoomState(client, room, SendLock.switched);
}
