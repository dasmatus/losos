/* Redrawing the typing line (src/chat/typing.ts) when someone starts or
 * stops typing in any room the page knows. */

import * as React from "react";
import { ClientEvent, EventType, type MatrixClient, type MatrixEvent } from "matrix-js-sdk";

/** A number that moves whenever a room's typing list changes. The SDK
 *  re-emits a member's own typing change only for members it saw join, so
 *  this reads the m.typing events instead: the room has applied each one
 *  to its members by the time the client emits it. */
export function useTypingTick(client: MatrixClient): number {
  const [tick, setTick] = React.useState(0);
  React.useEffect(() => {
    const onEvent = (event: MatrixEvent): void => {
      if (event.getType() === EventType.Typing) setTick((n) => n + 1);
    };
    client.on(ClientEvent.Event, onEvent);
    return () => {
      client.off(ClientEvent.Event, onEvent);
    };
  }, [client]);
  return tick;
}
