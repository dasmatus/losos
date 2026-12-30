import * as React from "react";

/** The edge's relay into the box a part of the manage page is about
 *  (src/manage/), for `through` in lib/api.ts. Null on the box's own pages. */
export const BoxVia = React.createContext<string | null>(null);
