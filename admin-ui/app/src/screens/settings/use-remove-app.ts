import * as React from "react";
import { toast } from "@/components/ui/toast";
import { isAbort, isUnauthorized, postAppRemove } from "@/lib/api";
import { t } from "@/lib/i18n";

/** Takes an app off the box, then calls `done`. Whether it worked; a
 *  refusal is a toast with the box's words. */
export function useRemoveApp(done: () => void): (release: string) => Promise<boolean> {
  const latest = React.useRef(done);
  React.useEffect(() => {
    latest.current = done;
  });
  return React.useCallback(async (release: string) => {
    try {
      await postAppRemove(release);
      latest.current();
      return true;
    } catch (error) {
      if (!isUnauthorized(error) && !isAbort(error)) {
        const said = error instanceof Error ? error.message : "";
        toast.error(t("install.removeFailedTitle"), said.length > 0 ? said : t("install.failedFallback"), {
          help: "apps",
        });
      }
      return false;
    }
  }, []);
}
