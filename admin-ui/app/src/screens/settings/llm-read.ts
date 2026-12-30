import * as React from "react";
import { postLlmModels, type LlmResponse } from "@/lib/api";
import { failed, partRead, useLooseRead, type BoxRead } from "./box-read";

export type LlmState =
  | { kind: "off" }
  | { kind: "waiting" }
  | { kind: "unavailable" }
  | { kind: "failed"; message: string }
  | ({ kind: "ready" } & Extract<LlmResponse, { available: true }>);

export interface LlmData {
  state: LlmState;
  /** The network asked for; null lets the edge pick its first. */
  network: string | null;
  setNetwork: (network: string) => void;
  refresh: () => void;
}

enum Pace {
  /** While a model starts, or a meter waits or stops. */
  Changing = 30_000,
}

function changing(state: LlmState): boolean {
  if (state.kind !== "ready") return false;
  return (
    state.models.some((model) => model.group === "loading" || model.group === "down") ||
    state.meters.some((meter) => meter.state === "quoted" || meter.state === "ending")
  );
}

export function llmRead(network: string | null): BoxRead<LlmState> {
  return partRead<LlmState>(`models ${network ?? ""}`, {
    ask: async () => {
      const reply = await postLlmModels(network);
      return reply.available ? { kind: "ready", ...reply } : { kind: "unavailable" };
    },
    refused: failed,
    next: (state) => (changing(state) ? Pace.Changing : null),
  });
}

/** The edge's models and this box's meters, balances and lending, while
 *  `enabled`, which the market's own answer decides. */
export function useLlm(enabled: boolean): LlmData {
  const [network, setNetwork] = React.useState<string | null>(null);
  const read = React.useMemo(() => llmRead(network), [network]);
  const { state, refresh } = useLooseRead(read, enabled);
  return { state: state ?? { kind: enabled ? "waiting" : "off" }, network, setNetwork, refresh };
}
