/* The edge's own GraphQL API for its manage page, `/manage/api/graphql`,
 * with the edge's manage key as the Bearer token (src/lib/api.ts). Never
 * relayed into a box: that is the box's own API, in `box.ts`. */

import { call, refusal, type RequestOptions } from "@/lib/api";
import { Graph, type GraphAnswer } from "./client";

export type AskOptions = RequestOptions;

export const manage = new Graph<AskOptions>({
  send: (body, options) =>
    call<GraphAnswer>("/manage/api/graphql", { ...options, method: "POST", contentType: "application/json", body }),
  refusal,
});
