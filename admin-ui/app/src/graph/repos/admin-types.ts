/* Made by scripts/graph.ts from backend/src/forge/graph/schema/admin.graphql: change that. */

export interface AccountInput {
  full_name?: string | null;
  email?: string | null;
  /** Whether the account administers LosOS Repos; left out, it stays as it is. */
  admin?: boolean | null;
}

export interface EnsuredRepoInput {
  description?: string | null;
  private?: boolean | null;
  /** `private`, `internal` or `public`. */
  visibility?: string | null;
  default_branch?: string | null;
}
