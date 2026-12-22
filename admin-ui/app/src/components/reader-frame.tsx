import * as React from "react";

import { ShellFrame } from "@/components/app-shell";
import { loadMe, useMe } from "@/lib/api";
import { followAuth } from "@/lib/look";

/** The shell's outside for a site people read without the sidebar: a
 *  knowledge base (src/kb/) and a wiki space (src/wiki/). Whoever is signed
 *  in keeps their own background; a stranger, or a reader the box does not
 *  answer off its network, gets the pixels the sign-in dialog stands on. */
export function ReaderFrame(props: React.ComponentProps<"div">) {
  const me = useMe();
  const [asked, setAsked] = React.useState(false);
  React.useEffect(() => {
    followAuth();
    void loadMe()
      .catch(() => undefined)
      .finally(() => setAsked(true));
  }, []);
  return <ShellFrame signedOut={asked && me === null} {...props} />;
}
