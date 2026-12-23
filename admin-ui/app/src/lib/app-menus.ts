/* What this page gives the menu bar of macOS, in the LosOS app's window:
 * the sidebar's places, for Go, and what the open app lists in the command
 * palette (palette/app-actions.ts), for a menu of its own. A choice comes
 * back by its name. In a browser and on every other system there is no
 * such menu bar, and nothing here runs. */

import * as React from "react";
import { useSidebar } from "@/components/ui/sidebar";
import { useSiteGo } from "@/lib/site";
import { appActions, subscribeAppActions } from "@/palette/app-actions";
import { openPalette } from "@/palette/store";

/** A place in the sidebar, with the ones it folds away. */
export interface MenuPlace {
  label: string;
  to: string;
  children: MenuPlace[];
}

interface Given {
  pages: readonly MenuPlace[];
  app: { name: string; actions: { id: string; title: string }[] };
}

type Menus = (given: Given, chosen: (id: string) => void) => void;

/** The app's way in (src-tauri/src/frame.js), only there on macOS. */
function menuBar(): Menus | undefined {
  return (globalThis as { __LOSOS_APP__?: { menus?: Menus } }).__LOSOS_APP__?.menus;
}

/** The open app's actions as they are now: they change with every render,
 *  and say so only when an app comes or goes. */
function openApp(): Given["app"] {
  const open = appActions();
  const actions = (open?.actions ?? []).filter((action) => action.hidden !== true);
  return { name: open?.name ?? "", actions: actions.map(({ id, title }) => ({ id, title })) };
}

export function useAppMenus(pages: readonly MenuPlace[]): void {
  const go = useSiteGo();
  const { toggleSidebar } = useSidebar();
  const take = (id: string): void => {
    if (id === "search") openPalette();
    else if (id === "sidebar") toggleSidebar();
    else if (id.startsWith("go:")) go(id.slice(3));
    else if (id.startsWith("run:")) appActions()?.actions.find((action) => action.id === id.slice(4))?.run();
  };
  const latest = React.useRef({ pages, take });
  latest.current = { pages, take };

  React.useEffect(() => {
    const menus = menuBar();
    if (menus === undefined) return;
    let given = "";
    const give = (): void => {
      const next: Given = { pages: latest.current.pages, app: openApp() };
      const said = JSON.stringify(next);
      if (said === given) return;
      given = said;
      menus(next, (id) => latest.current.take(id));
    };
    give();
    const timer = setInterval(give, 1000);
    const leave = subscribeAppActions(give);
    return () => {
      clearInterval(timer);
      leave();
    };
  }, []);
}
