/* The knowledge bases' GraphQL API, open to readers nobody signed in. */

import { byCookie } from "./cookie";

export type { AskOptions } from "./cookie";

export const sites = byCookie("/kb/api/graphql", () => window.location.assign(`/auth/?rd=${encodeURIComponent(window.location.href)}`), true);
