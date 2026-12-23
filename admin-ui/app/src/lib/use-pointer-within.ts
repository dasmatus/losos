import * as React from "react";

/** Calls `enter` and `leave` as the pointer crosses the element's edge in
 *  the document. React's own handlers follow the React tree, so they miss
 *  what another component draws into the element (`HeldElement`). */
export function usePointerWithin(element: HTMLElement | null, enter: () => void, leave: () => void): void {
  const latest = React.useRef({ enter, leave });
  latest.current = { enter, leave };
  React.useEffect(() => {
    if (element === null) return;
    const entered = (): void => latest.current.enter();
    const left = (): void => latest.current.leave();
    element.addEventListener("mouseenter", entered);
    element.addEventListener("mouseleave", left);
    return () => {
      element.removeEventListener("mouseenter", entered);
      element.removeEventListener("mouseleave", left);
    };
  }, [element]);
}
