/* Made by scripts/graph.ts from backend/graphql/pages.graphql: change that. */

export interface Pages {
  pages: unknown;
  /** A version for `/api/pages/style.css?v=`, or null for none. */
  style: string | null;
}

export interface PagesStyleSetInput {
  source: string;
}

export interface PageSource {
  id: string;
  /** The administrator's file, or the default when there is none. */
  source: string;
  default: string;
  custom: boolean;
  /** LosOS's default moved on since the page was changed. */
  defaultChanged: boolean;
  history: PageCommit[];
}

export interface PageCommit {
  commit: string;
  at: string;
  by: string;
  message: string;
}

export interface PageSaveInput {
  source: string;
}
