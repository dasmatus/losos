import type { RepairAttempt, RepairChange } from "@/graph/box/repairs-types";
import { intlTag, type MessageKey } from "@/lib/i18n";
import type { useT } from "@/lib/i18n-react";
import repairs from "@/i18n/repairs";

type Say = ReturnType<typeof useT>;

const known = (key: string): key is MessageKey => key in repairs;

/** Why the attempt ended as it did. */
export function reasonOf(attempt: RepairAttempt, t: Say): string | null {
  const key = `repairs.code.${attempt.state === "running" ? "running" : attempt.code}`;
  return known(key) ? t(key, { image: attempt.image ?? "" }) : null;
}

export function stateOf(attempt: RepairAttempt, t: Say): string {
  const key = `repairs.state.${attempt.state}`;
  return known(key) ? t(key) : attempt.state;
}

/** What was changed: the names of the settings, never their values. */
export function changesOf(attempt: RepairAttempt, t: Say): string | null {
  if (attempt.changes.length === 0) return null;
  const one = (change: RepairChange): string => {
    const key = `repairs.set.${change.set}`;
    return known(key) ? t(key, { name: change.name }) : change.set;
  };
  const what = new Intl.ListFormat(intlTag()).format(attempt.changes.map(one));
  return t(attempt.state === "done" ? "repairs.changed" : "repairs.tried", { what });
}

/** A day and a time, from unix seconds. */
export function clock(seconds: number): string {
  const options = { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" } as const;
  return new Date(seconds * 1000).toLocaleString(intlTag(), options);
}
