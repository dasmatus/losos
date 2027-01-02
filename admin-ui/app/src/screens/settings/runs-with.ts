import type { MessageKey } from "@/lib/i18n";
import { draftOn, type Draft } from "./needs";

/* Features that are on by default and start only once the box shares
 * something: modules/docker/swarm-side.nix for hivemind, and
 * lososInternal.sideLive in modules/options.nix for Mail and Mesh CI. */

interface RunsWith {
  /** Any one of these lists starts it, once everything in the list is on. */
  any: string[][];
  why: MessageKey;
}

const side = [["sharingLocally"], ["sharingMyStorage", "cluster.enable"]];

const features: Record<string, RunsWith> = {
  "hivemind.enable": {
    any: [["sharingLocally"], ["sharingMyStorage"], ["cluster.enable"], ["autoprovision.enable"]],
    why: "features.idle.hive",
  },
  "mail.enable": { any: side, why: "features.idle.side" },
  "ci.enable": { any: side, why: "features.idle.side" },
};

/** What the feature `name`, which is on, still waits for, or null when it
 *  runs with the draft as it stands. */
export function idleWhy(form: Draft, name: string): MessageKey | null {
  const feature = features[name];
  if (feature === undefined) return null;
  return feature.any.some((all) => all.every((option) => draftOn(form, option))) ? null : feature.why;
}
