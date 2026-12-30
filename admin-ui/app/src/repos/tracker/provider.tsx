import * as React from "react";
import { loadMe } from "@/lib/api";
import { followPins } from "@/lib/pins";
import { ask } from "../questions";
import { useMe } from "../store";
import { useReadAside } from "../use-read";
import { TrackerContext } from "./store";

/** The projects, people and labels every page of LosOS Repos may name. Only
 *  the issues wait for them (routes.tsx); elsewhere they come in later. */
export function TrackerProvider({ children }: { children: React.ReactNode }) {
  const me = useMe();
  const known = me !== null;
  const { data, reload } = useReadAside(known ? ask.home() : null);
  // Which of Mail, Chat and Contacts this person has, for the hand-overs,
  // and the sidebar's pins, which an administrator may add issues to.
  React.useEffect(() => {
    if (known)
      void loadMe()
        .then(() => followPins())
        .catch(() => null);
  }, [known]);
  const value = React.useMemo(() => ({ home: data, reloadHome: reload }), [data, reload]);
  return <TrackerContext.Provider value={value}>{children}</TrackerContext.Provider>;
}
