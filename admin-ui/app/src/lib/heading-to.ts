/* Where the person is heading, before they arrive.
 *
 * The page on screen stays until the next one is ready (lib/screens.ts), so
 * the router's own location lags behind the address bar for that moment. The
 * sidebar marks the destination from the address bar instead, so a click is
 * answered at once; and a link a pointer rests on has its screen prepared. */
import * as React from "react";
import { useLocation } from "react-router-dom";
import { prepareScreen } from "./screens";
import { hrefParts, routeIn, useSiteBase } from "./site";

enum Rest {
  /** How long a pointer rests on a link before its screen is fetched. */
  Ms = 60,
}

/** Not in every browser the pages are read in. */
interface WithNavigation {
  navigation?: Pick<EventTarget, "addEventListener" | "removeEventListener">;
}

class AddressBar {
  static follow(this: void, changed: () => void): () => void {
    const { navigation } = window as unknown as WithNavigation;
    navigation?.addEventListener("currententrychange", changed);
    return () => navigation?.removeEventListener("currententrychange", changed);
  }

  static read(this: void): string {
    return window.location.pathname + window.location.search;
  }
}

/** The address the person has asked for, as the sidebar shows it. */
export function useHeadingTo(): { path: string; search: string } {
  const here = useLocation();
  const base = useSiteBase();
  const followed = React.useSyncExternalStore(AddressBar.follow, AddressBar.read);
  if ((window as unknown as WithNavigation).navigation !== undefined) {
    const { path, search } = hrefParts(followed);
    return { path, search };
  }
  return { path: base === "" ? here.pathname : `${base}${here.pathname}`, search: here.search };
}

/** Prepare the screen behind any link of the page that is about to be used. */
export function usePreparedLinks(enabled: boolean): void {
  const base = useSiteBase();
  React.useEffect(() => {
    if (!enabled) return;
    let resting: ReturnType<typeof setTimeout> | undefined;
    const prepare = (event: Event) => {
      const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
      if (!(link instanceof HTMLAnchorElement) || link.origin !== window.location.origin) return null;
      const path = routeIn(base, link.pathname);
      return path === null ? null : () => void prepareScreen(path + link.search);
    };
    const rest = (event: Event) => {
      clearTimeout(resting);
      const go = prepare(event);
      if (go !== null) resting = setTimeout(go, Rest.Ms);
    };
    const press = (event: Event) => prepare(event)?.();
    document.addEventListener("pointerover", rest, { passive: true });
    document.addEventListener("focusin", rest);
    document.addEventListener("pointerdown", press, { passive: true });
    return () => {
      clearTimeout(resting);
      document.removeEventListener("pointerover", rest);
      document.removeEventListener("focusin", rest);
      document.removeEventListener("pointerdown", press);
    };
  }, [enabled, base]);
}
