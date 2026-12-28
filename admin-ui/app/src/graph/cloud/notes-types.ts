/* Made by scripts/graph.ts from backend/graphql-cloud/notes.graphql: change that. */

export interface VaultRoot {
  /** The nearest folder at or above it that holds `.obsidian`. */
  root: string | null;
}

export interface KnowledgeBases {
  available: boolean;
  sites: KnowledgeBase[];
}

export interface KnowledgeBase {
  id: number;
  folderId: number;
  /** The folder now, or null once it was deleted. */
  folder: string | null;
  slug: string;
  title: string;
  /** `anyone`, or `box` for people signed in to this box. */
  audience: string;
  /** Unix seconds. */
  created: number;
}

export interface KnowledgeBaseCreateInput {
  path: string;
  title?: string | null;
  audience: string;
}

export interface KnowledgeBaseUpdateInput {
  title?: string | null;
  audience?: string | null;
}
