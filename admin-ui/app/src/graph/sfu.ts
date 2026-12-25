/* The calls' GraphQL API, `/calls/api/graphql` (backend/src/calls/). Only
 * LosOS Login signs in there, by its cookie: the spare key is never sent,
 * and a refusal does not sign the tab out. */

import { ApiError } from "@/lib/api";
import { Graph, type GraphAnswer } from "./client";

export interface AskOptions {
  signal?: AbortSignal;
}

async function send(body: string, { signal }: AskOptions): Promise<GraphAnswer> {
  const response = await fetch("/calls/api/graphql", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "same-origin",
    body,
    ...(signal === undefined ? {} : { signal }),
  });
  // A box without calls answers with the admin page, or refuses the POST.
  const answer = (await response.json().catch(() => null)) as (GraphAnswer & { error?: string }) | null;
  if (response.ok && answer !== null) return answer;
  throw new ApiError(response.ok ? 404 : response.status, answer?.error ?? `HTTP ${response.status}`);
}

export const sfu = new Graph<AskOptions>({
  send,
  refusal: (status, message) => new ApiError(status, message),
});
