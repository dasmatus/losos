import * as pulls from "@/graph/repos/pulls";
import type { PullCounts, PullOverview, StackedPull } from "@/graph/repos/pull-lists-types";
import type { Issue, Login } from "../api";
import type { Label } from "../tracker/api";

/* The list of a repository's pull requests as LosOS Repos answers it
 * (backend/src/forge/graph/schema/pull-lists.graphql). */

export interface ListedPull extends Issue {
  labels: Label[];
  assignees: Login[];
  overview: PullOverview | null;
}

export type PullsState = "open" | "closed";

export function listPulls(owner: string, repo: string, state: PullsState, signal?: AbortSignal): Promise<ListedPull[]> {
  return pulls.pulls<ListedPull[]>({ owner, repo, state }, { signal });
}

export function countPulls(owner: string, repo: string, signal?: AbortSignal): Promise<PullCounts> {
  return pulls.pullCounts({ owner, repo }, { signal });
}

export function stackOf(owner: string, repo: string, number: number, signal?: AbortSignal): Promise<StackedPull[]> {
  return pulls.pullStack({ owner, repo, number }, { signal });
}
