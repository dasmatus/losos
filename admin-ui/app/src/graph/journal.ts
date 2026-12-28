/* The log reader's GraphQL API, `/api/logs/graphql` (backend/src/logs/),
 * which answers while lososd does not. It takes the same sign-in. */

import { call, refusal, type RequestOptions } from "@/lib/api";
import { Graph, type GraphAnswer } from "./client";

export type AskOptions = RequestOptions;

export const journal = new Graph<AskOptions>({
  send: (body, options) =>
    call<GraphAnswer>("/api/logs/graphql", { ...options, method: "POST", contentType: "application/json", body }),
  refusal,
});
