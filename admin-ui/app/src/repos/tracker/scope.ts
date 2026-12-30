import type { Filter, GroupBy, Layout, Project, View } from "./api";

/* What an issues screen lists: its own filter, narrowed by the address
 * (?layout=board&assignee=me&open=LOS-12). */

/** What a screen lists before the person narrows it. */
export type Scope =
  | { kind: "mine" }
  | { kind: "all" }
  | { kind: "project"; project: Pick<Project, "key">; backlog: boolean }
  | { kind: "view"; view: View };

function scopeFilter(scope: Scope): Filter {
  switch (scope.kind) {
    case "mine":
      return { assignee: ["me"], category: ["active"] };
    case "all":
      return { category: ["active"] };
    case "project":
      return plainProject(scope.project.key, scope.backlog);
    case "view":
      return scope.view.query;
  }
}

/** A project's issues before anyone narrows them. */
export function plainProject(key: string, backlog = false): Filter {
  return backlog ? { project: [key], category: ["backlog"] } : { project: [key] };
}

/** The filter the address adds to the scope's. */
function fromParams(params: URLSearchParams): Filter {
  const list = (k: string) => (params.get(k) ?? "").split(",").filter((v) => v !== "");
  const f: Filter = {};
  for (const k of ["category", "assignee", "label", "cycle", "project"] as const) {
    const v = list(k);
    if (v.length > 0) f[k] = v;
  }
  const prio = list("priority").map(Number).filter((n) => Number.isInteger(n));
  if (prio.length > 0) f.priority = prio;
  const q = params.get("q");
  if (q !== null && q !== "") f.q = q;
  const sort = params.get("sort");
  if (sort === "priority" || sort === "updated" || sort === "created" || sort === "due") f.sort = sort;
  return f;
}

export interface Listing {
  layout: Layout;
  groupBy: GroupBy;
  /** What the address adds. */
  extra: Filter;
  /** What the filter bar shows. */
  filter: Filter;
  /** What the box is asked for. */
  asked: Filter;
}

export function listing(scope: Scope, params: URLSearchParams): Listing {
  const extra = fromParams(params);
  const filter: Filter = { ...scopeFilter(scope), ...extra };
  const view = scope.kind === "view" ? scope.view : undefined;
  const layout = (params.get("layout") as Layout | null) ?? view?.layout ?? "list";
  const groupBy = (params.get("group") as GroupBy | null) ?? view?.groupBy ?? (scope.kind === "project" ? "state" : "project");
  // A board shows every state; a list of a project hides what is over
  // unless asked.
  const board = layout === "board" && scope.kind === "project" && extra.category === undefined;
  return { layout, groupBy, extra, filter, asked: board ? { ...filter, category: undefined } : filter };
}
