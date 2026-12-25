/* The GraphQL APIs the pages call. Each has a folder of `.graphql` files
 * and gets one of typed functions, `src/graph/<name>/`, that call it
 * through `src/graph/<name>.ts`, written by hand. */

export interface Area {
  /** The folder under src/graph/, and the file and export that calls it. */
  name: string;
  /** Where its schema is, from the repository's root. */
  schema: string;
  /** What nginx takes off a path before the service sees its route. */
  base: string;
  /** The path its requests are posted to. */
  endpoint: string;
}

export const areas: readonly Area[] = [
  { name: "box", schema: "backend/graphql", base: "", endpoint: "/api/graphql" },
  { name: "cloud", schema: "backend/graphql-cloud", base: "", endpoint: "/cloud/api/graphql" },
  { name: "sites", schema: "backend/graphql-kb", base: "", endpoint: "/kb/api/graphql" },
  { name: "folder", schema: "backend/graphql-office", base: "", endpoint: "/office/api/graphql" },
  { name: "repos", schema: "backend/src/forge/graph/schema", base: "/repos", endpoint: "/repos/api/graphql" },
  { name: "forum", schema: "backend/src/forum/graph", base: "", endpoint: "/api/forum/graphql" },
  { name: "journal", schema: "backend/src/logs", base: "", endpoint: "/api/logs/graphql" },
  { name: "sfu", schema: "backend/src/calls", base: "", endpoint: "/calls/api/graphql" },
  { name: "manage", schema: "edge/graph/graphql-manage", base: "", endpoint: "/manage/api/graphql" },
];

/** Where the schema folders are: beside this package, or where the Nix
 *  check put them, since its source is this package alone. */
export function schemaRoot(): string {
  return Bun.env.LOSOS_GRAPHQL_ROOT ?? `${import.meta.dir}/../../../..`;
}
