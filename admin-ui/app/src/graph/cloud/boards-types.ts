/* Made by scripts/graph.ts from backend/graphql-cloud/boards.graphql: change that. */

export interface Boards {
  boards: Board[];
}

export interface Board {
  id: number;
  title: string;
  color: string | null;
  owner: string;
  archived: boolean;
  /** Unix seconds. */
  updated: number;
}

export interface BoardFull {
  id: number;
  title: string;
  color: string | null;
  owner: string;
  archived: boolean;
  /** Unix seconds. */
  updated: number;
  labels: BoardLabel[];
  members: string[];
  columns: BoardColumn[];
}

export interface BoardLabel {
  id: number;
  name: string;
  color: string | null;
}

export interface BoardColumn {
  id: number;
  title: string;
  position: number;
  cards: BoardCard[];
}

export interface BoardCard {
  id: number;
  title: string;
  description: string;
  position: number;
  /** Unix seconds. */
  due: number | null;
  archived: boolean;
  /** Unix seconds. */
  doneAt: number | null;
  labels: string[];
  assignees: string[];
  comments: BoardComment[];
}

export interface BoardComment {
  author: string;
  body: string;
  /** Unix seconds. */
  created: number;
}
