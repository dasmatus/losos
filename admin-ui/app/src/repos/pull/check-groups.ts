import type { Checks } from "../api";
import { type Outcome, outcomes } from "../pull-list/marks";

/* A commit's checks by how they ended, counted as the box counts them for
 * the list (backend/forge-core/src/pulls/check_tally.rs). */

export type Check = Checks["statuses"][number];
export type CheckGroup = { outcome: Outcome; checks: Check[] };

function outcomeOf(state: string): Outcome {
  switch (state) {
    case "success":
    case "warning":
      return "success";
    case "failure":
    case "error":
      return "failure";
    case "cancelled":
    case "skipped":
      return state;
    default:
      return "pending";
  }
}

/** The groups that hold a check, the one that matters most first. */
export function checkGroups(statuses: Check[]): CheckGroup[] {
  return outcomes()
    .map((outcome) => ({ outcome, checks: statuses.filter((s) => outcomeOf(s.state) === outcome) }))
    .filter((g) => g.checks.length > 0);
}
