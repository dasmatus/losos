/* The edge's manage page (src/manage/) shows one box's panes from the
 * company edge: every /api/ path then goes to the edge, which relays it into
 * that box (`/manage/api/boxes/<id>/api/…`), and the stored token is the
 * edge's manage key rather than a box's. Null is the box's own page. */
let routeBase: string | null = null;

/** Ask with every /api/ call sent through `base`, the manage page's box; null
 *  is this box. A call takes its address as it starts, so `ask` starts its
 *  calls before it first waits. */
export function through<T>(base: string | null, ask: () => T): T {
  const before = routeBase;
  routeBase = base;
  try {
    return ask();
  } finally {
    routeBase = before;
  }
}

/** Where a call to `path` goes from this page: the box's own route, or the
 *  edge's relay into the box the manage page shows. */
export function apiPath(path: string): string {
  return routeBase !== null && path.startsWith("/api/") ? routeBase + path : path;
}
