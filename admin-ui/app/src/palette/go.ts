/* Where a picked row of the palette leads: a page of this document by the
 * router, any other page by a page load, an action by running it. */

import type { useNavigate } from "react-router-dom";
import { hrefParts, routeIn } from "@/lib/site";
import { startTask } from "./handoff";
import type { Target } from "./items";

/* A LosOS Repos address on this document (`/git`, `/repos/…`). */
function isGitAddress(href: string): boolean {
  return href === "/repos" || href.startsWith("/repos/");
}

/* `base` is the router's basename (lib/site.tsx): a route is the admin
 * page's, so from LosOS Cloud it is a page load; an address in LosOS Cloud
 * is a router move there and a page load from anywhere else. */
export function go(target: Target, newTab: boolean, navigate: ReturnType<typeof useNavigate>, base: string): void {
  switch (target.kind) {
    case "route":
      if (base !== "") window.location.assign(target.to);
      else navigate(target.to, target.state === undefined ? undefined : { state: target.state });
      return;
    case "href": {
      if (newTab || target.newTab === true) {
        window.open(target.href, "_blank", "noopener");
        return;
      }
      // `/git` is folded into this document (lib/site.tsx routeIn): a
      // LosOS Repos address navigates in-app; anything else still loads.
      const { path, search, hash } = hrefParts(target.href);
      const route = routeIn(base, path);
      if (route === null) window.location.assign(target.href);
      else if (base === "" && route === path && !isGitAddress(path)) window.location.assign(target.href);
      else navigate({ pathname: route, search, hash });
      return;
    }
    case "task":
      if (startTask(target.id)) return;
      go(/^\/(cloud|chat)\//.test(target.path) ? { kind: "href", href: target.path } : { kind: "route", to: target.path }, false, navigate, base);
      return;
    case "run":
      target.run();
      return;
  }
}
