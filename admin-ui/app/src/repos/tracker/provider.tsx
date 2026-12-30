import * as React from "react";
import { loadMe } from "@/lib/api";
import { followPins } from "@/lib/pins";
import { useLoad, useMe, useVisitor } from "../store";
import { tracker } from "./api";
import { TrackerContext } from "./store";

/** The tracker's home answer, shared by the issues screens and the sidebar. */
export function TrackerProvider({ children }: { children: React.ReactNode }) {
  const me = useMe();
  const visitor = useVisitor();
  const home = useLoad((signal) => (me === null ? Promise.resolve(null) : tracker.home(signal)), [me?.login]);
  // Which of Mail, Chat and Contacts this person has, for the hand-overs,
  // and the sidebar's pins, which an administrator may add issues to.
  React.useEffect(() => {
    if (me !== null && !visitor)
      void loadMe()
        .then(() => followPins())
        .catch(() => null);
  }, [me, visitor]);
  const value = React.useMemo(() => ({ home: home.data, loading: home.loading, reloadHome: home.reload }), [home.data, home.loading, home.reload]);
  return <TrackerContext.Provider value={value}>{children}</TrackerContext.Provider>;
}
