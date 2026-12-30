/* Links to LosOS Cloud from anywhere in the shell: a card of the Overview, a
 * pin, a message. Many are written as plain addresses, in text the box drew
 * among others, so a click is caught here once and goes to the router. */
import * as React from "react";
import { useNavigate } from "react-router-dom";
import { inCloud } from "@/cloud/address";
import { routeIn } from "./site";

/** Where a plain click leads in LosOS Cloud, or null. */
function cloudLink(event: MouseEvent): string | null {
  const plain = event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;
  // A router link has had its click by now.
  if (event.defaultPrevented || !plain || !(event.target instanceof Element)) return null;
  const link = event.target.closest("a[href]");
  if (!(link instanceof HTMLAnchorElement) || link.origin !== window.location.origin) return null;
  if ((link.target !== "" && link.target !== "_self") || link.hasAttribute("download")) return null;
  if (!inCloud(link.pathname) || routeIn("", link.pathname) === null) return null;
  return link.pathname + link.search + link.hash;
}

export function useCloudLinks(): void {
  const navigate = useNavigate();
  React.useEffect(() => {
    const follow = (event: MouseEvent) => {
      const href = cloudLink(event);
      if (href === null) return;
      event.preventDefault();
      void navigate(href);
    };
    document.addEventListener("click", follow);
    return () => document.removeEventListener("click", follow);
  }, [navigate]);
}
