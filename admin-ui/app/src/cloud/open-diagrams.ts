
import { registerOpener } from "./openers";
import { Workflow } from "@keyline-icons/react";

/* A JSON Canvas file (.canvas, the format Obsidian Canvas writes) opens in
 * LosOS Diagrams, which reads and saves it through this service's own API. */

/** Where a diagram shared from another box opens: in its live room there. */
export function sharedDiagramHref(share: string, file: number): string {
  return `/diagrams/?share=${encodeURIComponent(share)}&fileId=${file}`;
}

registerOpener({
  id: "diagrams",
  label: "dg.cloud.opener",
  icon: Workflow,
  accepts: (entry) => /\.canvas$/i.test(entry.name),
  href: (entry) => `/diagrams/?file=${encodeURIComponent(entry.path)}`,
});
