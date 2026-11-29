/* LosOS Git's routes live under `/git` in the one admin document.
 *
 * Before it was folded into the main SPA, Git was a document of its own
 * with `<BrowserRouter basename="/git">`, so every `<Link to="/…">` and
 * `navigate("/…")` named a Git-internal path and the router put `/git`
 * back. There is one router at the root now and `<Routes>` cannot nest a
 * second basename, so internal links are built as addresses on the box.
 *
 * Deliberate choice: a `/git`-prefixed path helper (`gp`) applied at the
 * call sites, NOT rewriting every link to a nested relative route. Public
 * URLs are unchanged — `/git`, `/git/<owner>/<name>`, `/git/issues/…`,
 * `/git/<owner>/<name>/tree/…`, `/git/<owner>/<name>/pulls/…`, … — and a
 * link's rendered `href` is exactly what it was; only where it is built
 * changed. `/git/api/v1` is not a page and is never produced here. */

/** The router base every Git screen sits under. */
export const GIT_BASE = "/git";

/**
 * A Git-internal path (`"/"`, `"/issues"`, `"/o/n"`, `"/o/n/pulls/1"`, …)
 * as an address on the box: `gp("/issues")` → `"/git/issues"`.
 * Already-`/git`-prefixed addresses are returned unchanged.
 */
export function gp(path: string): string {
  if (path === GIT_BASE || path.startsWith(`${GIT_BASE}/`)) return path;
  const rest = path === "" ? "/" : path.startsWith("/") ? path : `/${path}`;
  // `gp("/")` → `/git`; react-router serves both `/git` and `/git/`.
  return rest === "/" ? GIT_BASE : `${GIT_BASE}${rest}`;
}

/**
 * The Git-internal path inside `GIT_BASE`: `gitPathname("/git/o/n")` →
 * `"/o/n"`, `gitPathname("/git")` → `"/"`. Used where the Git screens
 * inspect `useLocation().pathname`, which now names the address on the
 * box; before the fold `<BrowserRouter basename="/git">` stripped `/git`.
 */
export function gitPathname(pathname: string): string {
  if (pathname === GIT_BASE) return "/";
  if (pathname.startsWith(`${GIT_BASE}/`)) {
    const rest = pathname.slice(GIT_BASE.length);
    return rest === "" ? "/" : rest;
  }
  return pathname;
}
