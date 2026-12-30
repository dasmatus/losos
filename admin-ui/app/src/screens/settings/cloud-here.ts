import { cloudAvailable } from "@/lib/cloud-files";
import { partRead, usePartRead } from "./box-read";

export const cloudHereRead = partRead<boolean>("cloud here", { ask: cloudAvailable, refused: () => false });

/** Whether this box runs LosOS Cloud for the person signed in; `false`
 *  until it has answered. */
export function useCloudHere(): boolean {
  return usePartRead(cloudHereRead).state ?? false;
}
