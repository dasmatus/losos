import type { ListedPull } from "./api";

/* What a list of pull requests is narrowed to and how it is sorted, read
 * from the page's address (?q=beans&label=bug&label=soil&sort=oldest) and
 * applied to the rows. */

/** What a list can be narrowed by; the names are the address's own. */
export type Facet = "author" | "label" | "assignee" | "review" | "checks";

export type Sort = "newest" | "oldest" | "updated" | "comments";

export interface Asked {
  q: string;
  sort: Sort;
  picked: Record<Facet, string[]>;
}

export function facets(): Facet[] {
  return ["author", "label", "assignee", "review", "checks"];
}

export function sorts(): Sort[] {
  return ["newest", "oldest", "updated", "comments"];
}

export function readAsked(params: URLSearchParams): Asked {
  const some = (facet: Facet) => [...new Set(params.getAll(facet))].filter((v) => v !== "");
  return {
    q: params.get("q") ?? "",
    sort: sorts().find((s) => s === params.get("sort")) ?? "newest",
    picked: { author: some("author"), label: some("label"), assignee: some("assignee"), review: some("review"), checks: some("checks") },
  };
}

/** The address with `value` of a facet picked, or no longer. */
export function toggled(params: URLSearchParams, facet: Facet, value: string): URLSearchParams {
  const next = new URLSearchParams(params);
  const now = next.getAll(facet);
  next.delete(facet);
  for (const v of now.includes(value) ? now.filter((x) => x !== value) : [...now, value]) next.append(facet, v);
  return next;
}

/** The address with one plain value set, or taken out when it is empty. */
export function withValue(params: URLSearchParams, name: "q" | "sort" | "state", value: string): URLSearchParams {
  const next = new URLSearchParams(params);
  if (value === "") next.delete(name);
  else next.set(name, value);
  return next;
}

/** The address with nothing narrowed; the sort and the state stay. */
export function cleared(params: URLSearchParams): URLSearchParams {
  const next = new URLSearchParams(params);
  for (const facet of facets()) next.delete(facet);
  next.delete("q");
  return next;
}

export function narrowed(asked: Asked): boolean {
  return asked.q.trim() !== "" || facets().some((facet) => asked.picked[facet].length > 0);
}

/** What a row has of a facet; `none` stands for nothing. */
export function valuesOf(pull: ListedPull, facet: Facet): string[] {
  const or = (values: string[]) => (values.length === 0 ? ["none"] : values);
  switch (facet) {
    case "author":
      return [pull.user.login];
    case "label":
      return pull.labels.map((l) => l.name);
    case "assignee":
      return or(pull.assignees.map((a) => a.login));
    case "review":
      return [pull.overview?.review ?? "none"];
    case "checks":
      return [pull.overview?.checks?.state ?? "none"];
  }
}

/** Every word of the search is in the title, a branch, a label, the
 *  author's name, or is the number (`12` or `#12`). */
function found(pull: ListedPull, q: string, nameOf: (login: string) => string): boolean {
  const text = [pull.title, pull.pull_request?.head, pull.pull_request?.base, nameOf(pull.user.login), ...pull.labels.map((l) => l.name)]
    .join("\n")
    .toLocaleLowerCase();
  const words = q.toLocaleLowerCase().split(/\s+/).filter((w) => w !== "");
  return words.every((w) => text.includes(w) || w.replace(/^#/, "") === String(pull.number));
}

function order(sort: Sort): (a: ListedPull, b: ListedPull) => number {
  const newest = (a: ListedPull, b: ListedPull) => b.created_at.localeCompare(a.created_at) || b.number - a.number;
  switch (sort) {
    case "newest":
      return newest;
    case "oldest":
      return (a, b) => newest(b, a);
    case "updated":
      return (a, b) => b.updated_at.localeCompare(a.updated_at) || newest(a, b);
    case "comments":
      return (a, b) => (b.overview?.comments ?? 0) - (a.overview?.comments ?? 0) || newest(a, b);
  }
}

/** The rows to show. One value of a facet is enough; every facet counts. */
export function applied(pulls: readonly ListedPull[], asked: Asked, nameOf: (login: string) => string): ListedPull[] {
  const fits = (pull: ListedPull) =>
    facets().every((facet) => {
      const wanted = asked.picked[facet];
      return wanted.length === 0 || valuesOf(pull, facet).some((v) => wanted.includes(v));
    });
  return pulls.filter((pull) => fits(pull) && found(pull, asked.q, nameOf)).sort(order(asked.sort));
}
