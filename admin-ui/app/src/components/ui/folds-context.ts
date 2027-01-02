import * as React from "react";

/* What a titled PaneSection (rows.tsx) needs from the PaneFolds (folds.tsx)
 * around it. Null outside one, and inside an accordion of a page's own (the
 * Apps pane's LosOS Cloud and LosOS Repos), where the sections stay flat
 * rather than folding inside a fold. */

export interface Folds {
  /** Count a fold in; the returned function counts it out. `closed` starts it
   *  closed even as the first of the page. */
  register(value: string, closed?: boolean): () => void;
  /** Open a fold, for a link to something inside it. */
  reveal(value: string): void;
}

export const FoldsContext = React.createContext<Folds | null>(null);
