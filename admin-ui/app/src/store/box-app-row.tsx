import { Hint } from "@/components/hint";
import { usePins, useSavePins } from "@/components/pins-dialog";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { TableCell, TableRow } from "@/components/ui/table";
import type { InstalledApp } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { isPinned, toggled } from "@/lib/pins";
import { Pin as PinIcon, PinOff, SquareArrowOutUpRight } from "@keyline-icons/react";

/* One app that runs on the box: its name and state, a link to its page on
 * its LAN port, a pin for the sidebar and Remove. */

function phaseKey(phase: InstalledApp["phase"]): MessageKey {
  return `install.phase.${phase}`;
}

export function BoxAppRow({
  record,
  disabled,
  onRemove,
  onBox,
}: {
  record: InstalledApp;
  disabled: boolean;
  onRemove: () => void;
  /** False on a company edge's page (src/manage/): the app's port is on the
   *  box's own network, and the sidebar pins belong to the box's people. */
  onBox: boolean;
}) {
  const t = useT();
  const busy = record.phase === "installing" || record.phase === "removing";
  // Every address of the box answers on the app's port, so the page's own
  // host reaches it: the .local name, or the address the owner typed.
  const href =
    onBox && record.phase === "running" && record.appPort !== null
      ? `http://${window.location.hostname}:${record.frontPort}/`
      : null;
  return (
    <TableRow data-testid="box-app" data-release={record.release}>
      <TableCell className="w-full max-w-56 max-sm:max-w-32">
        <span className="block truncate font-medium">{record.title ?? record.release}</span>
      </TableCell>
      <TableCell>
        <AppState record={record} />
      </TableCell>
      <TableCell className="text-muted max-md:hidden">{record.runAs}</TableCell>
      <TableCell className="py-1.5 text-right">
        <span className="inline-flex items-center gap-1.5">
          {href !== null && (
            <a href={href} target="_blank" rel="noreferrer noopener" className={buttonVariants({ size: "sm", variant: "ghost" })}>
              {t("install.open")}
              <KeylineIcon icon={SquareArrowOutUpRight} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </a>
          )}
          {onBox && <AppPin release={record.release} />}
          <Button size="sm" variant="ghost" disabled={disabled || busy} onClick={onRemove}>
            {t("install.remove")}
          </Button>
        </span>
      </TableCell>
    </TableRow>
  );
}

/** The state, which says more where there is more: why it did not start, or
 *  that it runs without a page to open. */
function AppState({ record }: { record: InstalledApp }) {
  const t = useT();
  const badge = (
    <Badge variant={record.phase === "running" ? "ok" : record.phase === "failed" ? "crit" : "neutral"}>
      {t(phaseKey(record.phase))}
    </Badge>
  );
  const more =
    record.phase === "failed" ? record.message : record.phase === "running" && record.appPort === null ? t("install.noPort") : null;
  return more === null ? badge : <Hint text={more}>{badge}</Hint>;
}

/* Pins an app to the sidebar (lib/pins.ts); the pin opens it on its port
 * once it runs, and the Store until then. */
function AppPin({ release }: { release: string }) {
  const t = useT();
  const state = usePins();
  const { busy, save } = useSavePins();
  if (state.status !== "ready") return null;
  const pin = { kind: "app", release } as const;
  const pinned = isPinned(state.pins, pin);
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-pressed={pinned}
      aria-label={t(pinned ? "pins.unpin" : "pins.pin", { name: release })}
      title={t(pinned ? "pins.unpinShort" : "pins.pinShort")}
      disabled={busy || (!pinned && state.pins.length >= state.limit)}
      onClick={() => void save(toggled(state.pins, pin))}
      className={pinned ? "text-accent" : undefined}
    >
      <KeylineIcon icon={pinned ? PinOff : PinIcon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );
}
