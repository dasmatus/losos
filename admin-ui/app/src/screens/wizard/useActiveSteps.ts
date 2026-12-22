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

/** `keyless`: a password is set, and this tab has no spare key to show. */
export function useActiveSteps(setup: SetupQuery, keyless: boolean): ActiveSteps {
  const secure = useTrustedHttps();
  const skipTrust = trustFulfilled(setup, secure);
  const steps = React.useMemo(
    () => STEP_IDS.filter((id) => !(skipTrust && id === "trust") && !(keyless && id === "key")),
    [skipTrust, keyless],
  );
  return { steps, skipTrust };
}
