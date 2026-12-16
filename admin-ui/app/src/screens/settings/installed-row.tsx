import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/progress";
import { usePins, useSavePins } from "@/components/pins-dialog";
import type { InstalledApp } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { isPinned, toggled } from "@/lib/pins";
import { cn } from "@/lib/utils";
import { Pin as PinIcon, PinOff, SquareArrowOutUpRight } from "@keyline-icons/react";
import { StackRow } from "./rows";

/* One installed app on the Apps pane: its name and state, a link to its
 * page on its LAN port, a pin for the sidebar and Remove. */

// ── Installed apps ────────────────────────────────────────────────────────

const PHASE_KEY = {
  installing: "install.phase.installing",
  removing: "install.phase.removing",
  running: "install.phase.running",
  failed: "install.phase.failed",
} as const satisfies Record<InstalledApp["phase"], MessageKey>;

export function InstalledRow({
  record,
  disabled,
  last,
  onRemove,
  onBox = true,
}: {
  record: InstalledApp;
  disabled: boolean;
  last: boolean;
  onRemove: () => void;
  /** False on a company edge's page (src/manage/): the app's port is on the
   *  box's own network, and the sidebar pins belong to the box's people. */
  onBox?: boolean;
}) {
  const t = useT();
  const busy = record.phase === "installing" || record.phase === "removing";
  // The forward listens on every address of the box, so the page's own host
  // reaches it: the .local name, or the IP address the owner typed.
  const href =
    onBox && record.phase === "running" && record.appPort !== null
      ? `http://${window.location.hostname}:${record.frontPort}/`
      : null;
  return (
    <StackRow last={last}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <p className="flex flex-wrap items-center gap-2 text-sm leading-snug text-ink">
            <span className="font-mono">{record.release}</span>
            <Badge variant={record.phase === "running" ? "ok" : record.phase === "failed" ? "crit" : "neutral"}>
              {busy && <Spinner size={12} label={t(PHASE_KEY[record.phase])} />}
              {t(PHASE_KEY[record.phase])}
            </Badge>
          </p>
          <p className="mt-0.5 text-[12.5px] leading-snug text-muted">
            {t("install.madeHere", { title: record.title ?? record.release, user: record.runAs })}
          </p>
          {record.phase === "failed" && record.message !== null && (
            <p className="mt-1 text-[12.5px] leading-snug text-crit">{record.message}</p>
          )}
          {record.phase === "running" && record.appPort === null && (
            <p className="mt-1 text-[12.5px] leading-snug text-muted">{t("install.noPort")}</p>
          )}
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          {href !== null && (
            <a
              href={href}
              target="_blank"
              rel="noreferrer noopener"
              className={cn(
                "inline-flex items-center gap-1.5 rounded-control px-2 py-1",
                "text-[12.5px] text-accent transition-colors duration-150 hover:bg-accent-wash",
              )}
            >
              {t("install.open")}
              <KeylineIcon icon={SquareArrowOutUpRight} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </a>
          )}
          {onBox && <InstalledPin release={record.release} />}
          <Button size="sm" variant="ghost" disabled={disabled || busy} onClick={onRemove}>
            {t("install.remove")}
          </Button>
        </div>
      </div>
    </StackRow>
  );
}

/* Pin an installed app to the sidebar (lib/pins.ts); the pin opens it on
 * its port once it runs, and this pane until then. */
function InstalledPin({ release }: { release: string }) {
  const t = useT();
  const state = usePins();
  const { busy, save } = useSavePins();
  if (state.status !== "ready") return null;
  const pin = { kind: "app", release } as const;
  const pinned = isPinned(state.pins, pin);
  return (
    <Button
      size="sm"
      variant="ghost"
      aria-pressed={pinned}
      aria-label={t(pinned ? "pins.unpin" : "pins.pin", { name: release })}
      disabled={busy || (!pinned && state.pins.length >= state.limit)}
      onClick={() => void save(toggled(state.pins, pin))}
      className={cn("gap-1.5", pinned && "text-accent")}
    >
      <KeylineIcon icon={pinned ? PinOff : PinIcon} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t(pinned ? "pins.unpinShort" : "pins.pinShort")}
    </Button>
  );
}

