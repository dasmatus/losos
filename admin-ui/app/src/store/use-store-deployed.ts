import { getDeployed, Pace, refreshDeployed, type DeployedList } from "@/lib/deployed";
import { useDeployed } from "@/lib/use-deployed";
import { pageRead, usePageRead } from "@/screens/settings/box-read";

/** The first answer about the apps and services, which the Store's pages
 *  wait for before they are drawn. */
export const deployedRead = pageRead<DeployedList>("store deployed", {
  ask: async () => {
    await refreshDeployed();
    return getDeployed();
  },
  refused: getDeployed,
});

/** The list for a page of the Store: there when the page is drawn, and kept
 *  fresh while it is open. */
export function useStoreDeployed(): DeployedList {
  usePageRead(deployedRead);
  return useDeployed(Pace.Page);
}
