import * as React from "react";

/* The open Dialog a component is drawn in, or undefined outside of one.
 *
 * A modal <dialog> is in the browser's top layer: whatever a popup's portal
 * puts on <body> is painted behind it, whatever its z-index, and is inert.
 * A popup is portalled into this element instead. */
export const LayerContext = React.createContext<HTMLElement | undefined>(undefined);

export const useLayer = (): HTMLElement | undefined => React.useContext(LayerContext);
