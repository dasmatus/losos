import * as React from "react";
import { cloudAvailable } from "@/lib/cloud-files";

/** Whether this box runs LosOS Cloud for the person signed in; `false`
 *  until it has answered. */
export function useCloudAvailable(): boolean {
  const [available, setAvailable] = React.useState(false);
  React.useEffect(() => {
    let live = true;
    void cloudAvailable().then((yes) => live && setAvailable(yes));
    return () => {
      live = false;
    };
  }, []);
  return available;
}
