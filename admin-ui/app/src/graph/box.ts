/* The box's own GraphQL API, `/api/graphql`, signed in the way every other
 * call to lososd is (src/lib/api.ts). */

import { ApiError, apiPath, type CallOptions, call, getToken, refusal, type RequestOptions } from "@/lib/api";
import { mayBeSomeone } from "@/lib/session";
import { Graph, type GraphAnswer } from "./client";

export type AskOptions = RequestOptions & Pick<CallOptions, "anonymous">;

/** Whether a question has anyone to answer: a key, or LosOS Login's cookie. */
async function hasAsker({ token, anonymous }: AskOptions): Promise<boolean> {
  return (anonymous !== true && (token ?? getToken()) !== null) || (await mayBeSomeone());
}

export const box = new Graph<AskOptions>({
  async send(body, options) {
    // Before the first wait: `through` (lib/api-path.ts) holds only until then.
    const address = apiPath("/api/graphql");
    if (!(await hasAsker(options))) throw new ApiError(401, "unauthorized");
    return call<GraphAnswer>(address, { ...options, method: "POST", contentType: "application/json", body });
  },
  refusal,
});
