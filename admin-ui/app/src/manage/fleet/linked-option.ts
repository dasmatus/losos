import * as React from "react";
import { useLocation } from "react-router-dom";

enum Follow {
  /** A slow computer is still opening folds seconds after the page is drawn. */
  Ms = 5000,
}

const moves = ["wheel", "touchstart", "pointerdown", "keydown"];

/** For the row of one option: a box links here with the option's name as the
 *  hash, and the row it names comes into view, its fold opened by folds.tsx. */
export function useLinkedOption(name: string): { place: React.RefObject<HTMLDivElement | null>; linked: boolean } {
  const place = React.useRef<HTMLDivElement>(null);
  const linked = decodeURIComponent(useLocation().hash.slice(1)) === name;
  React.useEffect(() => {
    const row = place.current;
    if (!linked || row === null) return;
    // Folds and cards above the row still grow, and each of them moves it.
    const grown = new ResizeObserver(() => row.scrollIntoView({ block: "center" }));
    grown.observe(document.body);
    const fold = row.closest('[data-slot="accordion-content"]');
    if (fold !== null) grown.observe(fold);
    // Whoever scrolls by then has the page to themselves.
    const stop = () => grown.disconnect();
    for (const move of moves) window.addEventListener(move, stop, { once: true, passive: true });
    const settled = setTimeout(stop, Follow.Ms);
    return () => {
      clearTimeout(settled);
      stop();
      for (const move of moves) window.removeEventListener(move, stop);
    };
  }, [linked]);
  return { place, linked };
}
