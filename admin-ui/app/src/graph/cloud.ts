/* LosOS Cloud's GraphQL API. */

import { byCookie } from "./cookie";

export type { AskOptions } from "./cookie";

export const cloud = byCookie("/cloud/api/graphql", () => window.location.reload());
