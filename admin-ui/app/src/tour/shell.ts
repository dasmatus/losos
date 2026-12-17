/* What the app shell needs of the tour: whether it is open, and the tour
 * for someone who is not the box's owner, owed once per person per browser
 * (store.ts `welcome`): opened the first time a member or a guest is signed
 * in here, never for an administrator or the spare key, whose tour the
 * setup wizard opens. */

import * as React from "react";
import { useMe } from "@/lib/api";
import { audienceOf } from "./features";
import { isTourOpen, subscribeTour, welcome } from "./store";

/** Open the owner's tour: the setup wizard's last step. */
export { startTour } from "./store";

/** Whether the tour is open; once `ready`, it opens the member's tour for
 *  a person known to be one. */
export function useTourOpen(ready: boolean): boolean {
  const me = useMe();
  const name = me !== null && audienceOf(me) === "member" ? me.name : null;
  React.useEffect(() => {
    if (ready && name) welcome(name);
  }, [ready, name]);
  return React.useSyncExternalStore(subscribeTour, isTourOpen, () => false);
}
