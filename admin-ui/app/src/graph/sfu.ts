/* The calls' GraphQL API, `/calls/api/graphql` (backend/src/calls/). Only
 * LosOS Login signs in there, by its cookie: the spare key is never sent,
 * and a refusal does not sign the tab out. */

import { ApiError } from "@/lib/api";
import { mayBeSomeone } from "@/lib/session";
import { Graph, type GraphAnswer } from "./client";
import { readingAddress } from "./reading";

export interface AskOptions {
  signal?: AbortSignal;
}

enum Address {
  Graph = "/calls/api/graphql",
}

async function send(body: string, { signal }: AskOptions): Promise<GraphAnswer> {
  const reading = readingAddress(Address.Graph, body);
  if (reading !== null && !(await mayBeSomeone(signal))) throw new ApiError(401, "signed out");
  const response = await fetch(reading ?? Address.Graph, {
    ...(reading === null ? { method: "POST", headers: { "Content-Type": "application/json" }, body } : {}),
    credentials: "same-origin",
    cache: "no-store",
    ...(signal === undefined ? {} : { signal }),
  });
  // A box without calls answers with the admin page.
  const answer = (await response.json().catch(() => null)) as (GraphAnswer & { error?: string }) | null;
  if (response.ok && answer !== null) return answer;
  throw new ApiError(response.ok ? 404 : response.status, answer?.error ?? `HTTP ${response.status}`);
}

export const sfu = new Graph<AskOptions>({
  send,
  refusal: (status, message) => new ApiError(status, message),
});
