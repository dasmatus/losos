import * as React from "react";
import { getProfile, type Profile } from "@/lib/api";
import type { DocMeta } from "./api";
import type { PresenceUser } from "./cursors";
import { accentFor, nameOf } from "./people";

/** This person as the others in a file see them: the colour and picture of
 *  their profile on this box; until it answers, the colour their name gives. */
export function useMyself({ name, address }: DocMeta["me"]): PresenceUser {
  const login = nameOf(address);
  const [profile, setProfile] = React.useState<Profile | null>(null);
  React.useEffect(() => {
    const ac = new AbortController();
    getProfile(login, { signal: ac.signal }).then(setProfile, () => {});
    return () => ac.abort();
  }, [login]);
  return React.useMemo(
    () => ({ name, address, accent: profile?.accent ?? accentFor(login), picture: profile?.picture ?? null }),
    [name, address, login, profile?.accent, profile?.picture],
  );
}
