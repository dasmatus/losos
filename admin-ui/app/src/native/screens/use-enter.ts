import * as React from "react";

import { desk, type View } from "../desk";
import { glue, words } from "../glue";

/** Where a sign-in with `losos` stands; `stuck` says why it stopped. */
export type Stage = { kind: "getting" } | { kind: "signing" } | { kind: "stuck"; said: string };

export interface Entering {
  stage: Stage | null;
  url: string;
  enter: (url: string, accepted: string | null) => Promise<void>;
  /** The same at a start, which downloads nothing nobody asked for. */
  reenter: (url: string) => Promise<void>;
  again: () => void;
  /** Open the box as a computer without `losos` does: LosOS Login asks. */
  without: () => void;
  leave: () => void;
}

/** Into a checked box: get `losos` if it is missing, then sign in with it.
 *  Where there is no `losos` for this computer, the box opens at once. */
export function useEnter(last: View): Entering {
  const [target, setTarget] = React.useState({ url: last.url ?? "", accepted: null as string | null });
  const [stage, setStage] = React.useState<Stage | null>(
    last.problem === null ? null : { kind: "stuck", said: [last.problem.message, last.problem.help].filter(Boolean).join(" ") },
  );
  const stuck = (refused: unknown) => setStage({ kind: "stuck", said: words(refused) });

  const go = async (url: string, accepted: string | null, get: boolean) => {
    setTarget({ url, accepted });
    setStage({ kind: "signing" });
    try {
      const { published, found } = await desk.state();
      if (!published || (!found && !get)) {
        await glue.openBox(url, accepted);
        return;
      }
      if (!found) {
        setStage({ kind: "getting" });
        await desk.get();
        setStage({ kind: "signing" });
      }
      await desk.signIn(url, accepted);
    } catch (refused) {
      stuck(refused);
    }
  };

  const enter = (url: string, accepted: string | null) => go(url, accepted, true);

  return {
    stage,
    url: target.url,
    enter,
    reenter: (url) => go(url, null, false),
    again: () => void enter(target.url, target.accepted),
    without: () => void glue.openBox(target.url, target.accepted).catch(stuck),
    leave: () => setStage(null),
  };
}
