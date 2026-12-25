/* The box's own GraphQL API, `/api/graphql`, signed in the way every other
 * call to lososd is (src/lib/api.ts). */

import { type CallOptions, call, refusal, type RequestOptions } from "@/lib/api";
import { Graph, type GraphAnswer } from "./client";

export type AskOptions = RequestOptions & Pick<CallOptions, "anonymous">;

export const box = new Graph<AskOptions>({
  send: (body, options) =>
    call<GraphAnswer>("/api/graphql", { ...options, method: "POST", contentType: "application/json", body }),
  refusal,
});
