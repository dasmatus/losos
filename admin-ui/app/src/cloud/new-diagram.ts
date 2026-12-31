/* A new diagram in the open folder: "Untitled diagram.canvasx", then
 * "Untitled diagram 2.canvasx" and on, open in LosOS Diagrams. */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { useSiteGo } from "@/lib/site";
import { failed } from "./dialogs";
import { createFree } from "./office/paper/new";
import { diagramHref } from "./open-diagrams";
import { bump } from "./store";

/** An empty JSON Canvas, laid out as Diagrams writes one. */
function empty(): string {
  return `${JSON.stringify({ nodes: [], edges: [] }, null, 2)}\n`;
}

export function useNewDiagram(folder: string): { make: () => void; making: boolean } {
  const t = useT();
  const go = useSiteGo();
  const [making, setMaking] = React.useState(false);
  const make = () => {
    setMaking(true);
    createFree(folder, t("dg.cloud.untitled"), "canvasx", empty()).then(
      (entry) => {
        bump();
        go(diagramHref(entry.path));
      },
      (error: unknown) => {
        setMaking(false);
        failed(t("dg.cloud.newFailed"), error);
      },
    );
  };
  return { make, making };
}
