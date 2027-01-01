import * as React from "react";
import { useLocation, useNavigate, type Location } from "react-router-dom";
import { hrefParts, routeIn, useSiteBase } from "@/lib/site";
import { destination } from "./destination";
import { useAnswer } from "./reading";

export interface Place {
  /** The page to draw, or null while the browser goes to another app. */
  at: Location | null;
  /** Why the address leads nowhere. */
  error: unknown;
}

/** The page an address of LosOS Cloud stands for (destination.ts). It is
 *  drawn at once, and the address follows. */
export function usePlace(): Place {
  const here = useLocation();
  const base = useSiteBase();
  const navigate = useNavigate();
  const { value: href, error } = useAnswer(destination(here.pathname, here.search));
  React.useEffect(() => {
    if (href === null) return;
    const { path, search, hash } = hrefParts(href);
    if (routeIn(base, path) === null) window.location.replace(href);
    else navigate({ pathname: path, search, hash }, { replace: true });
  }, [href, base, navigate]);
  if (href === null) return { at: error === null ? here : null, error };
  const { path, search, hash } = hrefParts(href);
  return { at: routeIn("/cloud", path) === null ? null : { ...here, pathname: path, search, hash, state: null }, error };
}
