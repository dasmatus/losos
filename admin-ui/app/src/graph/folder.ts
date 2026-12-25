/* LosOS Office over a plain folder. */

import { byCookie } from "./cookie";

export type { AskOptions } from "./cookie";

export const folder = byCookie("/office/api/graphql", () => window.location.reload());
