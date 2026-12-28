/* LosOS Diagrams at /diagrams, a screen of the admin UI inside its top bar
 * and sidebar: one card holding the top bar, the layers panel on the left,
 * the canvas with its floating tool bar, and the properties panel on the
 * right, as in Figma, over a canvas that works like Obsidian's. Boot runs
 * once per page: the core, LosOS Cloud, ordering, the machines, the
 * diagram from last time, and a `?file=` or `?share=&fileId=` address. */

import * as React from "react";
import { Card } from "@/components/ui/card";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { TooltipProvider } from "@/components/ui/tooltip";
import { t } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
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
import { readOrdering } from "./order";
import { Layers } from "./panels/layers";
import { Properties } from "./panels/properties";
import { ToolBar } from "./panels/tools";
import { TopBar } from "./panels/top-bar";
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
  const q = new URLSearchParams(window.location.search);
  const share = q.get("share");
  const id = Number(q.get("fileId"));
  const file = q.get("file");
  if (share && Number.isSafeInteger(id) && cloud) await ops().room.openShared(share, id);
  else if (file && cloud) await ops().files.openCloud(file);
  window.setInterval(() => ops().files.keepLast(), 2000);
  window.addEventListener("pagehide", () => ops().files.keepLast());
}

/* Boot's progress, shared by every mount of the screen. */
class Boot {
  static #state: { ready: boolean; error?: string } = { ready: false };
  static get state() { return Boot.#state; }
  static #started: Promise<void> | null = null;
  static get started() { return Boot.#started; }
  static readonly #watchers = new Set<() => void>();
  static get watchers() { return Boot.#watchers; }

  static start(): void {
    Boot.#started ??= bootOnce().then(
      () => Boot.set({ ready: true }),
      (e: unknown) => Boot.set({ ready: false, error: t("dg.failed", { detail: e instanceof Error ? e.message : String(e) }) }),
    );
  }

  static set(next: { ready: boolean; error?: string }): void {
    Boot.#state = next;
    for (const fn of Boot.#watchers) fn();
  }
}

function useBoot() {
  React.useEffect(() => Boot.start(), []);
  return React.useSyncExternalStore(
    (fn) => {
      Boot.watchers.add(fn);
      return () => Boot.watchers.delete(fn);
    },
    () => Boot.state,
  );
}

function Workbench() {
  const s = useDiagram();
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
  const boot = useBoot();
  const tr = useT();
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
          {boot.ready ? (
            <Workbench />
          ) : (
            <div role="status" className={cn("m-auto flex items-center gap-3 p-8 text-[13px] text-ink", boot.error && "text-crit")} data-testid="lab-splash">
              {!boot.error && <Spinner />}
              {boot.error ?? tr("dg.loading")}
            </div>
          )}
        </Card>
      </div>
    </TooltipProvider>
  );
}
