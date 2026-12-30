import { getTag } from "@/lib/api";
import { partRead, useLooseRead } from "@/screens/settings/box-read";
import { configsFromTag, type ConfigOption } from "./configs";

export interface Configs {
  /** Null while the box is asked, and when it did not answer. */
  options: readonly ConfigOption[] | null;
  failed: boolean;
  retry: () => void;
}

type Read = Pick<Configs, "options" | "failed">;

export const configsRead = partRead<Read>("store configs", {
  ask: async () => ({ options: configsFromTag(await getTag()), failed: false }),
  refused: (_error, last) => ({ options: last?.options ?? null, failed: true }),
});

/** The configs of this box (GET /api/tag), read whenever `active` turns on. */
export function useConfigs(active: boolean): Configs {
  const { state, refresh } = useLooseRead(configsRead, active);
  return { options: state?.options ?? null, failed: state?.failed ?? false, retry: refresh };
}
