import * as React from "react";
import { useLocation } from "react-router-dom";

/** For the row of one option: a box links here with the option's name as the
 *  hash, and the row it names comes into view, its fold opened by folds.tsx. */
export function useLinkedOption(name: string): { place: React.RefObject<HTMLDivElement | null>; linked: boolean } {
  const place = React.useRef<HTMLDivElement>(null);
  const linked = decodeURIComponent(useLocation().hash.slice(1)) === name;
  React.useEffect(() => {
    const row = place.current;
    if (!linked || row === null) return;
    const show = () => row.scrollIntoView({ block: "center" });
    // The fold grows open: until it has, the row has no place to scroll to.
    const grown = new ResizeObserver(show);
    grown.observe(row.closest('[data-slot="accordion-content"]') ?? row);
    const settled = setTimeout(() => grown.disconnect(), 1000);
    return () => {
      clearTimeout(settled);
      grown.disconnect();
    };
  }, [linked]);
  return { place, linked };
}
