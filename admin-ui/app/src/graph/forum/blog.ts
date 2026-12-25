/* Made by scripts/graph.ts from backend/src/forum/graph/blog.graphql: change that. */

import { forum, type AskOptions } from "../forum";
import type { ArticleInput, Published } from "./blog-types";

/** Publish MDX on the signed-in person's blog and tell their followers. With the slug of a post that is already there, it replaces that post. */
export function publishArticle<T = Published>(given: { input: ArticleInput }, options: AskOptions = {}): Promise<T> {
  return forum.ask("publishArticle", "mutation publishArticle($input: ArticleInput!) { publishArticle(input: $input) { article { id author slug title summary body html published updated } url } }", given, options);
}
