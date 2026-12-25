/* Made by scripts/graph.ts from backend/graphql-cloud/boards.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { BoardFull, Boards } from "./boards-types";

/** The boards the person owns or was given. */
export function boards<T = Boards>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("boards", "query boards { boards { boards { id title color owner archived updated } } }", {}, options);
}

/** One board with its columns and cards. */
export function board<T = BoardFull>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("board", "query board($id: Int!) { board(id: $id) { id title color owner archived updated labels { id name color } members columns { id title position cards { id title description position due archived doneAt labels assignees comments { author body created } } } } }", given, options);
}
