/* What a call looks like: the full-screen view with a tile per member (or,
 * while someone shares a screen, the screen in the middle and the members
 * beside it). Plain components with props; chat/calls.tsx owns the call and
 * passes them what to draw. The card that rings is ringing-card.tsx. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { CallDock } from "./call-dock";
import { CallTile, LiveProbe, Stage, type Screen, type Tile } from "./call-stage";
import type { WorkerStats } from "./e2ee-protocol";
import { KeyRound } from "@keyline-icons/react";

export type { Screen, Tile } from "./call-stage";

function grid(n: number): string {
  if (n <= 1) return "grid-cols-1";
  if (n === 2) return "grid-cols-1 sm:grid-cols-2";
  if (n <= 4) return "grid-cols-2";
  return "grid-cols-2 lg:grid-cols-3";
}

export interface CallViewProps {
  title: string;
  /* Drawn in the pulsing stage while an outgoing call rings. */
  titleAvatar?: React.ReactNode;
  tiles: Tile[];
  /* Everyone's screen tracks; the one coming in is drawn in the middle. */
  screens: Screen[];
  status: "connecting" | "waiting" | "live";
  micOff: boolean;
  cameraOff: boolean;
  sharing: boolean;
  /* The background behind the person on this browser's camera. */
  background: "black" | "real";
  stats: WorkerStats | null;
  onMic(): void;
  onCamera(): void;
  onShare(): void;
  onBackground(): void;
  onLeave(): void;
  /* More controls, after the built-in ones. */
  actions?: React.ReactNode;
  /* Next to the encryption label, such as the live-stream badge. */
  badges?: React.ReactNode;
  /* Drawn over the call, such as a panel a control opened. */
  children?: React.ReactNode;
}

export function CallView(p: CallViewProps) {
  const t = useT();
  const [live, setLive] = React.useState<ReadonlySet<number>>(new Set());
  const onLive = React.useCallback((pid: number, on: boolean) => {
    setLive((current) => {
      if (current.has(pid) === on) return current;
      const next = new Set(current);
      if (on) next.add(pid);
      else next.delete(pid);
      return next;
    });
  }, []);
  const share = p.screens.find((s) => (s.self ? p.sharing : live.has(s.pid))) ?? null;
  const status =
    p.status === "connecting" ? t("calls.connecting") : p.status === "waiting" ? t("calls.calling") : t("calls.ongoing");
  const pulsing = p.status !== "live";

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={p.title}
      data-call-view=""
      data-sharing={share?.pid ?? ""}
      className="fixed inset-0 z-50 flex flex-col gap-3 bg-ground p-3 sm:p-4"
    >
      {p.screens
        .filter((s) => !s.self)
        .map((s) => (
          <LiveProbe key={s.pid} screen={s} onChange={onLive} />
        ))}
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2 rounded-full border border-line bg-surface/90 px-3.5 py-1.5 shadow-card backdrop-blur-md">
          <span
            aria-hidden
            className={cn(
              "size-2 shrink-0 rounded-full",
              p.status === "live" ? "bg-ok" : "bg-accent animate-pulse",
            )}
          />
          <span className="truncate font-medium text-ink">{p.title}</span>
          <span className="shrink-0 text-[13px] text-muted">{status}</span>
        </div>
        <div className="flex shrink-0 items-center gap-2">
          {p.badges}
          <TooltipProvider>
            <Tooltip>
              <TooltipTrigger
                render={
                  <span
                    data-e2ee=""
                    /* The worker's counts, read by the call checks. */
                    data-sealed={p.stats?.sealed ?? 0}
                    data-opened={p.stats?.opened ?? 0}
                    data-refused={p.stats?.refused ?? 0}
                    data-without-key={p.stats?.withoutKey ?? 0}
                    className="inline-flex items-center gap-1.5 rounded-full border border-line bg-surface/90 px-2.5 py-1 text-[13px] text-ink shadow-card backdrop-blur-md"
                  />
                }
              >
                <KeylineIcon icon={KeyRound} size={15} className="text-accent" />
                {t("calls.encrypted")}
              </TooltipTrigger>
              <TooltipContent className="max-w-xs">
                <p>{t("calls.encryptedDetail")}</p>
                {p.stats ? (
                  <p className="mt-1 text-muted">
                    {t("calls.frames", {
                      sealed: p.stats.sealed,
                      opened: p.stats.opened,
                    })}
                  </p>
                ) : null}
              </TooltipContent>
            </Tooltip>
          </TooltipProvider>
        </div>
      </div>

      {share === null ? (
        <div className={cn("grid min-h-0 flex-1 auto-rows-fr gap-3", grid(p.tiles.length))}>
          {p.tiles.map((tile) => (
            <CallTile key={tile.pid} tile={tile} pulsing={pulsing} title={p.title} titleAvatar={p.titleAvatar} />
          ))}
        </div>
      ) : (
        /* A screen in the middle, the people beside it: a column on a
         * wide window, a row under it on a narrow one. */
        <div className="flex min-h-0 flex-1 flex-col gap-3 lg:flex-row">
          <Stage screen={share} />
          <aside
            data-call-strip=""
            className="flex shrink-0 gap-3 overflow-auto max-lg:h-32 lg:w-60 lg:flex-col"
          >
            {p.tiles.map((tile) => (
              <div key={tile.pid} className="grid aspect-video shrink-0 max-lg:h-full lg:w-full">
                <CallTile tile={tile} pulsing={pulsing} title={p.title} titleAvatar={p.titleAvatar} />
              </div>
            ))}
          </aside>
        </div>
      )}

      <CallDock
        micOff={p.micOff}
        cameraOff={p.cameraOff}
        sharing={p.sharing}
        background={p.background}
        onMic={p.onMic}
        onCamera={p.onCamera}
        onShare={p.onShare}
        onBackground={p.onBackground}
        onLeave={p.onLeave}
        actions={p.actions}
      />
      {p.children}
    </div>
  );
}
