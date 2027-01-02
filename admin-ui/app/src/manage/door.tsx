import * as React from "react";
import { Ground } from "@/kept/no-page";
import { usePageRead } from "@/screens/settings/box-read";
import { signInRead } from "./sign-in";
import { useSignedIn } from "./use-signed-in";

const GatewaySetup = React.lazy(() => import("./setup/page"));

/** The pages, or the setup of a gateway that has no administrator yet. A tab
 *  that is signed in when it opens does not ask. The pages have no Suspense
 *  around them here: its fallback would empty the page at every sign-in. */
export function Door({ children }: { children: React.ReactNode }) {
  const signedIn = useSignedIn();
  const [setup, setSetup] = React.useState(signedIn ? false : undefined);
  // The setup stays until the page behind it can be drawn.
  const drawn = React.useDeferredValue(signedIn);
  if (setup === false || drawn) return children;
  return (
    <React.Suspense fallback={<Ground />}>
      {setup ? <GatewaySetup onKey={() => setSetup(false)} /> : <Ask tell={setSetup} />}
    </React.Suspense>
  );
}

/** Ask the gateway whether it waits to be set up. */
function Ask({ tell }: { tell: (setup: boolean) => void }) {
  const { state: way } = usePageRead(signInRead);
  React.useLayoutEffect(() => tell(way.setup), [tell, way.setup]);
  return null;
}
