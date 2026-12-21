/* Which of the wizard's steps are active for this box and browser. */

import * as React from "react";
import { useTrustedHttps } from "@/offline/trust";
import { STEP_IDS, type StepId } from "./steps";
import type { SetupQuery } from "./useSetupState";

/** Whether the trust step has nothing left to ask for. */
export function trustFulfilled(setup: SetupQuery, secure: boolean): boolean {
  if (secure) return true;
  if (setup.kind === "absent") return true;
  if (setup.kind === "ready") {
    return !setup.state.tls || setup.state.certificate === null;
  }
  return false;
}

export interface ActiveSteps {
  steps: readonly StepId[];
  skipTrust: boolean;
}

export function useActiveSteps(setup: SetupQuery): ActiveSteps {
  const secure = useTrustedHttps();
  const skipTrust = trustFulfilled(setup, secure);
  const steps = React.useMemo(
    () => (skipTrust ? STEP_IDS.filter((id) => id !== "trust") : STEP_IDS),
    [skipTrust],
  );
  return { steps, skipTrust };
}
