import * as React from "react";
import type { PersonLike } from "@/components/person";
import { GitError, type User } from "./api";
import { ask } from "./questions";
import { useReadAside } from "./use-read";

/* What every page of the app shares: who is signed in, and the faces of
 * the people a page names. */

export const MeContext = React.createContext<User | null>(null);

/** Not signed in: someone reading what the box makes public. */
export const VisitorContext = React.createContext(false);

export function useVisitor(): boolean {
  return React.useContext(VisitorContext);
}

export function useMe(): User | null {
  return React.useContext(MeContext);
}

export function notFound(error: unknown): boolean {
  return error instanceof GitError && error.status === 404;
}

/** The person each LosOS Repos account is: their LosOS profile when the box
 *  has one by that name (the owner's account is `notshared`, found by their
 *  role or the name LosOS Login gave it), their initials otherwise. */
export type Faces = (login: string) => PersonLike;

const FacesContext = React.createContext<Faces>((login) => ({ name: login, displayName: login }));

export function useFaces(): Faces {
  return React.useContext(FacesContext);
}

export const FacesProvider = FacesContext.Provider;

export function useFaceBook(me: User | null): Faces {
  // A visitor has no profiles to read: they live behind LosOS Login. Without
  // them (they answer only on the LAN) a face is the person's initials.
  const profiles = useReadAside(me === null ? null : ask.people()).data;
  return React.useCallback(
    (login: string) => {
      const byName = profiles?.find((p) => p.name === login);
      if (byName !== undefined) return byName;
      const owner = login === "notshared" ? profiles?.find((p) => p.role === "owner") : undefined;
      if (owner !== undefined) return owner;
      if (me !== null && login === me.login && me.full_name !== "") {
        const byDisplay = profiles?.find((p) => p.displayName === me.full_name);
        if (byDisplay !== undefined) return byDisplay;
        return { name: login, displayName: me.full_name };
      }
      // Whoever wrote it on another site, before the repository came here.
      return { name: login, displayName: login.replace(/@.+$/u, "") };
    },
    [profiles, me],
  );
}
