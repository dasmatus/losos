import * as React from "react";
import { flushSync } from "react-dom";

import { wipe } from "@/screens/wizard/cells";
import { glue, GlueError, words, type Probe } from "../glue";
import type { Entering } from "./use-enter";

/** `start` is the boxes the app knows, or the address when it knows none. */
export type Step =
  | { kind: "start" }
  | { kind: "type" }
  | { kind: "person" }
  | { kind: "certificate"; probe: Probe }
  | { kind: "changed"; url: string }
  | { kind: "refused"; url: string; said: string; silent: boolean };

/** The way from an address to an open box. A found or saved box takes
 *  exactly the typed address's path: probe, the certificate when it is the
 *  box's own, then the sign-in. Being announced on the network trusts
 *  nothing. */
export function useConnect(entering: Entering, canvas: React.RefObject<HTMLCanvasElement | null>) {
  const [step, setStep] = React.useState<Step>({ kind: "start" });
  /** The address being asked, while it is. */
  const [asking, setAsking] = React.useState<string | null>(null);
  const moving = React.useRef(new AbortController());

  const move = (next: Step) => {
    moving.current.abort();
    moving.current = new AbortController();
    void wipe(canvas.current, () => flushSync(() => setStep(next)), moving.current.signal);
  };

  const ask = async (target: string): Promise<Step | null> => {
    try {
      const probe = await glue.probe(target);
      if (probe.changed) return { kind: "changed", url: probe.url };
      if (probe.certificate !== null && probe.pinned === null) return { kind: "certificate", probe };
      void entering.enter(probe.url, null);
      return null;
    } catch (refused) {
      const silent = refused instanceof GlueError && refused.code === "losos::unreachable";
      return { kind: "refused", url: target, said: words(refused), silent };
    }
  };

  const connect = async (target: string) => {
    setAsking(target);
    const next = await ask(target);
    setAsking(null);
    if (next !== null) move(next);
  };

  const trust = (probe: Probe) => {
    setStep({ kind: "start" });
    void entering.enter(probe.url, probe.certificate);
  };

  return { step, asking, move, connect, trust };
}
