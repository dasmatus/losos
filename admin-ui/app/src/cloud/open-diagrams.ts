
import { isCanvas } from "@/lib/canvas-files";
import { registerOpener } from "./openers";
import { Workflow } from "@keyline-icons/react";

/* A diagram (.canvasx, or .canvas, the JSON Canvas that Obsidian writes)
 * opens in LosOS Diagrams, which reads and saves it through this service's own API. */

/** Where the diagram at `path` opens. */
export function diagramHref(path: string): string {
  return `/diagrams/?file=${encodeURIComponent(path)}`;
}

/** Where a diagram shared from another box opens: in its live room there. */
export function sharedDiagramHref(share: string, file: number): string {
  return `/diagrams/?share=${encodeURIComponent(share)}&fileId=${file}`;
}

registerOpener({
  id: "diagrams",
  label: "dg.cloud.opener",
  icon: Workflow,
  accepts: (entry) => isCanvas(entry.name),
  href: (entry) => diagramHref(entry.path),
});
