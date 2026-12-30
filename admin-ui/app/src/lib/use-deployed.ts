import * as React from "react";
import { getDeployed, getServerDeployed, subscribeDeployed, watchDeployed, type DeployedList, type Pace } from "./deployed";

/** The box's apps and services, kept fresh at `pace`; null only reads what
 *  is known already. */
export function useDeployed(pace: Pace | null): DeployedList {
  React.useEffect(() => (pace === null ? undefined : watchDeployed(pace)), [pace]);
  return React.useSyncExternalStore(subscribeDeployed, getDeployed, getServerDeployed);
}
