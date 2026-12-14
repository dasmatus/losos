/* LosOS Repos's routes live under `/repos` in the one admin document.
 *
 * Before it was folded into the main SPA, Git was a document of its own
 * with `<BrowserRouter basename="/repos">`, so every `<Link to="/…">` and
 * `navigate("/…")` named a Git-internal path and the router put `/repos`
 * back. There is one router at the root now and `<Routes>` cannot nest a
 * second basename, so internal links are built as addresses on the box.
 *
 * Deliberate choice: a `/repos`-prefixed path helper (`gp`) applied at the
 * call sites, NOT rewriting every link to a nested relative route. Public
 * URLs are unchanged — `/repos`, `/repos/<owner>/<name>`, `/repos/issues/…`,
 * `/repos/<owner>/<name>/tree/…`, `/repos/<owner>/<name>/pulls/…`, … — and a
 * link's rendered `href` is exactly what it was; only where it is built
 * changed. `/repos/api/v1` is not a page and is never produced here. */

/** The router base every Git screen sits under. */
export const REPOS_BASE = "/repos";

/**
 * A Git-internal path (`"/"`, `"/issues"`, `"/o/n"`, `"/o/n/pulls/1"`, …)
 * as an address on the box: `gp("/issues")` → `"/repos/issues"`.
 * Already-`/repos`-prefixed addresses are returned unchanged.
 */
export function gp(path: string): string {
  if (path === REPOS_BASE || path.startsWith(`${REPOS_BASE}/`)) return path;
  const rest = path === "" ? "/" : path.startsWith("/") ? path : `/${path}`;
  // `gp("/")` → `/repos`; react-router serves both `/repos` and `/repos/`.
  return rest === "/" ? REPOS_BASE : `${REPOS_BASE}${rest}`;
}

/**
 * The Git-internal path inside `REPOS_BASE`: `reposPathname("/repos/o/n")` →
 * `"/o/n"`, `reposPathname("/repos")` → `"/"`. Used where the Git screens
 * inspect `useLocation().pathname`, which now names the address on the
 * box; before the fold `<BrowserRouter basename="/repos">` stripped `/repos`.
 */
export function reposPathname(pathname: string): string {
  if (pathname === REPOS_BASE) return "/";
  if (pathname.startsWith(`${REPOS_BASE}/`)) {
    const rest = pathname.slice(REPOS_BASE.length);
    return rest === "" ? "/" : rest;
  }
  return pathname;
}
