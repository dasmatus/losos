/* LosOS Diagrams at /diagrams, a screen of the admin UI inside its top bar
 * and sidebar: one card holding the top bar, the layers panel on the left,
 * the canvas with its floating tool bar, and the properties panel on the
 * right, as in Figma, over a canvas that works like Obsidian's. Boot runs
 * once per page: the core, LosOS Cloud, ordering, the machines and the
 * diagram from last time. Each visit then opens what its own address names,
 * `?file=` or `?share=&fileId=`. */

import * as React from "react";
import { useLocation } from "react-router-dom";
import { Card } from "@/components/ui/card";
import { toast } from "@/components/ui/toast";
import { TooltipProvider } from "@/components/ui/tooltip";
import { t } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { useKept } from "@/kept/use-kept";
import "./styles/canvas.css";
import "./styles/cards.css";
import "./styles/markdown.css";
import "./styles/chrome.css";
import "./styles/bodies.css";
import { probeCloud } from "./canvas/cloud";
import { watchMachines } from "./canvas/machines";
import { Core } from "./core";
import { readLast } from "./files";
import { Ops, ops, setOps } from "./ops";
import { showAddress } from "./ops/address";
import { readOrdering } from "./order";
import { useFixedPageSize } from "./page-size";
import { Layers } from "./panels/layers";
import { Properties } from "./panels/properties";
import { ToolBar } from "./panels/tools";
import { TopBar } from "./panels/top-bar";
import { UnopenedFile } from "./panels/unopened";
import { Stage } from "./stage/stage";
import { DiagramStore, setStore, useDiagram } from "./store";

async function bootOnce(): Promise<void> {
  const s = new DiagramStore(await Core.load());
  setStore(s);
  setOps(new Ops(s));
  s.onToast = (text, action) => void toast.done(text, undefined, { duration: action !== undefined ? 12000 : text.length > 90 ? 6000 : 3600, button: action });
  const [cloud, ordering] = await Promise.all([probeCloud(), readOrdering()]);
  s.cloud = cloud;
  s.ordering = ordering;
  watchMachines(s);
  const last = readLast();
  if (last) ops().files.load(last, "");
  window.setInterval(() => ops().files.keepLast(), 2000);
  window.addEventListener("pagehide", () => ops().files.keepLast());
}

/* Boot runs once however often the screen is opened; one that failed is kept
 * as what to say. */
class Boot {
  static #started: Promise<string | null> | null = null;

  static start(): Promise<string | null> {
    Boot.#started ??= bootOnce().then(
      () => null,
      (e: unknown) => t("dg.failed", { detail: e instanceof Error ? e.message : String(e) }),
    );
    return Boot.#started;
  }

  /** The core, then the file the address names. */
  static async visit(key: string, search: string): Promise<string | null> {
    const failed = await Boot.start();
    if (failed === null) await ops().address.follow(key, search);
    return failed;
  }
}

/** Start the core before the screen that needs it is opened. A pointer only
 *  rests on a link here, so the file behind it is not opened yet. */
export function readAhead(): void {
  void Boot.start();
}

function Workbench() {
  const s = useDiagram();
  const path = s.cloudFile?.path;
  const shared = Boolean(s.live?.from);
  const unopened = s.unopened !== null;
  // The address names what is on the canvas, so a reload or a step back does
  // not open a file the person has left.
  React.useEffect(() => {
    if (!unopened && !shared) showAddress(path);
  }, [path, shared, unopened]);
  if (s.unopened !== null) return <UnopenedFile {...s.unopened} />;
  return (
    <>
      <TopBar />
      <div className="flex min-h-0 flex-1">
        {s.ui.layers && (
          <div className="flex w-56 shrink-0 flex-col border-r border-line bg-surface max-md:hidden">
            <Layers />
          </div>
        )}
        <div className="relative min-w-0 flex-1">
          <Stage />
          <div className="pointer-events-none absolute inset-x-0 bottom-4 flex justify-center px-3">
            <ToolBar />
          </div>
        </div>
        {s.ui.props && (
          <div className="flex w-64 shrink-0 flex-col border-l border-line bg-surface max-lg:hidden">
            <Properties />
          </div>
        )}
      </div>
    </>
  );
}

/** /diagrams in the admin UI (App.tsx). */
export default function DiagramsScreen() {
  const { key, search } = useLocation();
  const { value: failed } = useKept(`diagrams visit ${key}`, () => Boot.visit(key, search));
  const tr = useT();
  useFixedPageSize();
  React.useEffect(() => {
    const before = document.title;
    document.title = "LosOS Diagrams";
    return () => {
      document.title = before;
    };
  }, []);
  return (
    <TooltipProvider>
      <div className="flex min-h-0 flex-1 flex-col" data-testid="lab">
        <h1 className="mb-3 text-[19px] leading-tight font-semibold tracking-tight">{tr("dg.title")}</h1>
        <Card className="flex min-h-[28rem] flex-1 flex-col overflow-hidden p-0">
          {failed === null ? (
            <Workbench />
          ) : (
            <p role="alert" className="m-auto p-8 text-[13px] text-crit">
              {failed}
            </p>
          )}
        </Card>
      </div>
    </TooltipProvider>
  );
}
