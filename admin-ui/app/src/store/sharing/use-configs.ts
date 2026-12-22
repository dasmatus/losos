import * as React from "react";
import { getTag } from "@/lib/api";
import { configsFromTag, type ConfigOption } from "./configs";

export interface Configs {
  /** Null while the box is asked, and when it did not answer. */
  options: readonly ConfigOption[] | null;
  failed: boolean;
  retry: () => void;
}

/** The configs of this box (GET /api/tag), read whenever `active` turns on. */
export function useConfigs(active: boolean): Configs {
  const [options, setOptions] = React.useState<readonly ConfigOption[] | null>(null);
  const [failed, setFailed] = React.useState(false);
  const retry = React.useCallback(() => {
    setFailed(false);
    getTag().then(
      (view) => setOptions(configsFromTag(view)),
      () => setFailed(true),
    );
  }, []);
  React.useEffect(() => {
    if (active) retry();
  }, [active, retry]);
  return { options, failed, retry };
}
