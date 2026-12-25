/* The Forum's and the blogs' own GraphQL API, `/api/forum/graphql`. nginx
 * tells the service who is signed in from the session cookie, so the box's
 * spare key is never sent there and a refusal never signs the tab out. */

import { call, refusal, type RequestOptions } from "@/lib/api";
import { Graph, type GraphAnswer } from "./client";

export type AskOptions = Pick<RequestOptions, "signal">;

export const forum = new Graph<AskOptions>({
  send: (body, { signal }) =>
    call<GraphAnswer>("/api/forum/graphql", {
      ...(signal === undefined ? {} : { signal }),
      anonymous: true,
      method: "POST",
      contentType: "application/json",
      body,
    }),
  refusal: (status, message, details) => refusal(status, message, details, { anonymous: true }),
});
