import * as React from "react";

enum Margin {
  /** How far outside the window a file is already drawn, in pixels. */
  Near = 1500,
}

/** Whether an element has come near the window. Once it has, it stays so:
 *  what was typed or unfolded in it is kept while the page scrolls. */
export function useNear(place: React.RefObject<HTMLElement | null>): boolean {
  const [near, setNear] = React.useState(false);
  // Before the first paint, so what is on screen never shows up empty.
  React.useLayoutEffect(() => {
    const element = place.current;
    if (near || element === null) return;
    const { top, bottom } = element.getBoundingClientRect();
    if (top < window.innerHeight + Margin.Near && bottom > -Margin.Near) {
      setNear(true);
      return;
    }
    const watcher = new IntersectionObserver(
      (seen) => {
        if (seen.some((entry) => entry.isIntersecting)) setNear(true);
      },
      { rootMargin: `${Margin.Near}px 0px` },
    );
    watcher.observe(element);
    return () => watcher.disconnect();
  }, [near, place]);
  return near;
}
