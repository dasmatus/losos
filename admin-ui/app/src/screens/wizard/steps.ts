/* The five steps, in order, and the arithmetic for moving between them.
 *
 * Split out of Wizard.tsx because StepRail.tsx needs the same list and the
 * same index, and a rail that disagrees with the state machine about how many
 * steps there are is the kind of bug nobody notices until a box is on a
 * stranger's desk.
 *
 * Steps are identified by name rather than by number. The order is data, so
 * inserting a step is one edit here. */

import { t, type MessageKey } from "@/lib/i18n";

export const STEP_IDS = ["trust", "password", "key", "passkey", "finish"] as const;

export type StepId = (typeof STEP_IDS)[number];

/* Message keys, read at render: a string here would freeze in the language
 * of import. */
const titles: Record<StepId, MessageKey> = {
  trust: "wizard.steps.trust",
  password: "wizard.steps.password",
  key: "wizard.steps.key",
  passkey: "wizard.steps.passkey",
  finish: "wizard.steps.finish",
};

/** The step's title in the current language. Call while rendering a
 *  component that used `useT()`. */
export function stepTitle(id: StepId): string {
  return t(titles[id]);
}

/** 0-based position of `id` among the steps this box has. */
export function stepIndex(id: StepId, steps: readonly StepId[]): number {
  return steps.indexOf(id);
}

/* The neighbours, or null at the ends.
 *
 * Returning null rather than clamping is deliberate: the wizard decides
 * whether Back exists by asking for one, and clamping would give it a Back
 * button on the first step that moves nowhere. */
export function nextStep(id: StepId, steps: readonly StepId[]): StepId | null {
  return steps[stepIndex(id, steps) + 1] ?? null;
}

export function previousStep(id: StepId, steps: readonly StepId[]): StepId | null {
  const index = stepIndex(id, steps);
  return index <= 0 ? null : (steps[index - 1] ?? null);
}
