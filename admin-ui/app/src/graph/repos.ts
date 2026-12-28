/* LosOS Repos's GraphQL API, `/repos/api/graphql`, asked the way its pages
 * ask (src/repos/ask.ts). */

import { type AskOptions, post, refused } from "@/repos/ask";
import { Graph } from "./client";

export type { AskOptions };

export const repos = new Graph<AskOptions>({
  send: post,
  refusal: (status, message, _details, options) => refused(status, message, options),
});
