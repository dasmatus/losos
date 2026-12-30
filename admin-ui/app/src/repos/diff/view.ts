import * as React from "react";

/* Whether the changes are shown in one column or side by side, kept in
 * this browser. A narrow window has room for one column alone. */

export type DiffView = "unified" | "split";

enum Kept {
  View = "losos-repos-diff-view",
}

function keptView(): DiffView {
  try {
    return window.localStorage.getItem(Kept.View) === "split" ? "split" : "unified";
  } catch {
    return "unified";
  }
}

function keepView(view: DiffView): void {
  try {
    window.localStorage.setItem(Kept.View, view);
  } catch {
    /* the choice lasts as long as the page */
  }
}

/** Tailwind's `md`, which also hides the choice (`max-md:hidden`). */
function wideWindow(): MediaQueryList {
  return window.matchMedia("(min-width: 48rem)");
}

function watchWidth(changed: () => void): () => void {
  const query = wideWindow();
  query.addEventListener("change", changed);
  return () => query.removeEventListener("change", changed);
}

/** The view chosen, the one there is room for, and how to choose. */
export function useDiffView(): { chosen: DiffView; view: DiffView; choose: (view: DiffView) => void } {
  const [chosen, setChosen] = React.useState(keptView);
  const wide = React.useSyncExternalStore(watchWidth, () => wideWindow().matches);
  const choose = (view: DiffView) => {
    keepView(view);
    setChosen(view);
  };
  return { chosen, view: wide ? chosen : "unified", choose };
}
