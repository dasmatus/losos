/* Send stays locked in a room while its confidentiality notice is up: the
 * person has to switch the conversation to SDSMM first. The notice and the
 * lock read the same per-room flag, so they appear and go together. */

import * as React from "react";
import type { MatrixClient, Room } from "matrix-js-sdk";
import { useSuperDuperSecure } from "./api";
import { readFlagged, readSwitched, SdsmmEvent } from "./storage";

/** Whether a room's notice is showing, read from what this browser keeps. */
export class SendLock {
  static held(suggestions: boolean, scope: string): boolean {
    return suggestions && readFlagged(scope) !== null && readSwitched(scope) === null;
  }
}

/** True while the notice is up in this room, so the composer cannot send. */
export function useSendLocked(client: MatrixClient, room: Room): boolean {
  const suggestions = useSuperDuperSecure()?.suggestions === true;
  const scope = `${client.getSafeUserId()}|${room.roomId}`;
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
  return SendLock.held(suggestions, scope);
}
