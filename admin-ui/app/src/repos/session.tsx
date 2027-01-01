import * as React from "react";
import { useKeptAside } from "@/kept/use-kept";
import { paintOwnAccent, paintOwnLook } from "@/lib/look";
import { whenSignedOut } from "./api";
import { FacesProvider, MeContext, useFaceBook, VisitorContext } from "./store";
import { readSession, SessionKey, type Session } from "./who";

/* LosOS Repos's session, shared by the screen and the shell's sidebar. It
 * sits above the shell on every screen and asks nothing until LosOS Repos is
 * the one shown (`on`), so opening it leaves the shell as it is. */

const SignedOutContext = React.createContext(false);

export function useGitSignedOut(): boolean {
  return React.useContext(SignedOutContext);
}

export function GitSession({ on, children }: { on: boolean; children: React.ReactNode }) {
  const session = useKeptAside(on ? SessionKey.Who : null, readSession).value;
  const me = session?.kind === "person" ? session.me : null;
  const known = me !== null;
  const ofThisBox = known && !me.matrix_id;
  const [signedOut, setSignedOut] = React.useState(false);
  React.useEffect(() => {
    // A 401 after the person was signed in means the session ended; before
    // that, it is a visitor's every call to a page that needs an account.
    if (!known) return;
    whenSignedOut(() => setSignedOut(true));
    return () => {
      whenSignedOut(() => {});
      setSignedOut(false);
    };
  }, [known]);
  React.useEffect(() => {
    // Someone of this box sees the background they picked.
    if (!ofThisBox) return;
    void paintOwnLook();
    void paintOwnAccent();
  }, [ofThisBox]);
  return (
    <SignedOutContext.Provider value={signedOut}>
      <Readership session={session}>{children}</Readership>
    </SignedOutContext.Provider>
  );
}

/** Tells everything inside who is reading. */
export function Readership({ session, children }: { session: Session | undefined; children: React.ReactNode }) {
  const me = session?.kind === "person" ? session.me : null;
  const faces = useFaceBook(me);
  return (
    <MeContext.Provider value={me}>
      <VisitorContext.Provider value={session?.kind === "visitor"}>
        <FacesProvider value={faces}>{children}</FacesProvider>
      </VisitorContext.Provider>
    </MeContext.Provider>
  );
}
