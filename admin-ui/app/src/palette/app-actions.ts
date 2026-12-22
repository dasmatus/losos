/* What the open app adds to the command palette while it is on screen.
 *
 * An app keeps only a short strip of controls and lists the rest of what it
 * can do here, so every action stays one search away. The app that mounts
 * last owns the group; leaving gives it back to the one before:
 *
 *   useAppActions(t("office.name"), [{ id: "bold", title: "Bold", … }]);
 *
 * The palette draws them first, under the app's name (command-palette.tsx). */

import * as React from "react";
import type { IconComponent } from "@/lib/icon";

export interface AppAction {
  id: string;
  title: string;
  icon: IconComponent;
  /** The keys that do the same, as `keyCaps` spells them. */
  keys?: readonly string[];
  /** Other words it is found by: "heading" for the style picker. */
  words?: string;
  /** Not offered right now: no slide to move, nothing selected. */
  hidden?: boolean;
  /** Offered only once something is typed: one of many, like a catalogue's rows. */
  whenTyped?: boolean;
  /** Deletes something: never the row Enter takes by itself. */
  careful?: boolean;
  run: () => void;
}

export interface AppActions {
  /** The app's name, the group's title. */
  name: string;
  actions: readonly AppAction[];
}

const mounted: AppActions[] = [];
const listeners = new Set<() => void>();

function changed(): void {
  for (const listener of listeners) listener();
}

export function subscribeAppActions(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function appActions(): AppActions | null {
  return mounted.at(-1) ?? null;
}

/** Offers `actions` in the palette while the calling component is mounted.
 *  The list is read when the palette opens, so it can change every render. */
export function useAppActions(name: string, actions: readonly AppAction[]): void {
  const latest = React.useRef<AppActions>({ name, actions });
  latest.current = { name, actions };
  React.useEffect(() => {
    const mine: AppActions = {
      get name() {
        return latest.current.name;
      },
      get actions() {
        return latest.current.actions;
      },
    };
    mounted.push(mine);
    changed();
    return () => {
      mounted.splice(mounted.indexOf(mine), 1);
      changed();
    };
  }, []);
}
