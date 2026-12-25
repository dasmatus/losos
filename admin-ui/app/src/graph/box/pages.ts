/* Made by scripts/graph.ts from backend/graphql/pages.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { PageSaveInput, PageSource, Pages, PagesStyleSetInput } from "./pages-types";

/** Every page an administrator changed, as HTML. */
export function pagesChanged<T = Pages>(options: AskOptions = {}): Promise<T> {
  return box.ask("pagesChanged", "query pagesChanged { pagesChanged { pages style } }", {}, options);
}

/** One page as MDX, with what the editor needs. */
export function pageRead<T = PageSource>(given: { page: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("pageRead", "query pageRead($page: String!) { pageRead(page: $page) { id source default custom defaultChanged history { commit at by message } } }", given, options);
}

/** Replace the administrators' stylesheet; each save is a commit. */
export function pagesStyleSet<T = Pages>(given: { input: PagesStyleSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("pagesStyleSet", "mutation pagesStyleSet($input: PagesStyleSetInput!) { pagesStyleSet(input: $input) { pages style } }", given, options);
}

/** Remove the administrators' stylesheet. */
export function pagesStyleRemove<T = Pages>(options: AskOptions = {}): Promise<T> {
  return box.ask("pagesStyleRemove", "mutation pagesStyleRemove { pagesStyleRemove { pages style } }", {}, options);
}

/** Save a page as MDX; each save is a commit, and one that does not read is refused. */
export function pageSave<T = Pages>(given: { page: string; input: PageSaveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("pageSave", "mutation pageSave($page: String!, $input: PageSaveInput!) { pageSave(page: $page, input: $input) { pages style } }", given, options);
}

/** Put a page back to LosOS's default. Its history stays. */
export function pageReset<T = Pages>(given: { page: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("pageReset", "mutation pageReset($page: String!) { pageReset(page: $page) { pages style } }", given, options);
}
