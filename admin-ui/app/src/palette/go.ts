/* Where a picked row of the palette leads: a page of this document by the
 * router, any other page by a page load, an action by running it. */

import type { useNavigate } from "react-router-dom";
import { hrefParts, routeIn } from "@/lib/site";
import { startTask } from "./handoff";
import type { Target } from "./items";

/* The apps of the shell that take a new address without a page load. */
function followsRouter(path: string): boolean {
  return /^\/(repos|cloud)(\/|$)/.test(path);
}

/* `base` is what this document holds (lib/site.tsx): LosOS Cloud's own
 * document reaches the shell's pages by a page load. */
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
      const { path, search, hash } = hrefParts(target.href);
      const route = routeIn(base, path);
      if (route === null || !followsRouter(route)) window.location.assign(target.href);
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
