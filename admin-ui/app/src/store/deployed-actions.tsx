import { Link } from "react-router-dom";
import { composeHref } from "@/apps/compose/target";
import { Hint } from "@/components/hint";
import { usePins, useSavePins } from "@/components/pins-dialog";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { TableCell } from "@/components/ui/table";
import { deployedHref, stateKey, type Deployed } from "@/lib/deployed";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { pinOf } from "@/lib/pin-view";
import { isPinned, toggled } from "@/lib/pins";
import { Pen, Pin as PinIcon, PinOff, SquareArrowOutUpRight } from "@keyline-icons/react";

/* What every row of an app or a Store service offers, on the Store's own
 * page and on Installed: its state, its page and its pin. */

/** The name and the state as two cells, or under each other on a phone. */
export function DeployedCells({ name, row }: { name: string; row: Deployed | undefined }) {
  return (
    <>
      <TableCell className="w-full max-w-56 max-sm:max-w-0">
        <span className="block truncate font-medium">{name}</span>
        {row !== undefined && (
          <span className="mt-1 block sm:hidden">
            <DeployedState row={row} />
          </span>
        )}
      </TableCell>
      <TableCell className="max-sm:hidden">{row !== undefined && <DeployedState row={row} />}</TableCell>
    </>
  );
}

/** The state, and on it why, where there is more to say. */
export function DeployedState({ row }: { row: Deployed }) {
  const t = useT();
  const badge = (
    <Badge variant={row.state === "running" ? "ok" : row.state === "failed" ? "crit" : "neutral"} data-testid="deployed-state" data-state={row.state}>
      {t(stateKey(row.state))}
    </Badge>
  );
  const noPage = row.state === "running" && row.frontPort === null ? t("install.noPort") : null;
  const why = row.message ?? (row.state === "unknown" ? t("deployed.unknownWhy") : noPage);
  return why === null ? badge : <Hint text={why}>{badge}</Hint>;
}

/** Its page in a new tab, while it runs and has one. */
export function DeployedOpen({ row }: { row: Deployed }) {
  const t = useT();
  const href = deployedHref(row);
  if (href === null) return null;
  return (
    <a
      href={href}
      target="_blank"
      rel="noreferrer noopener"
      aria-label={t("deployed.openLabel", { name: row.name })}
      className={buttonVariants({ size: "sm", variant: "ghost" })}
    >
      <span className="max-sm:sr-only">{t("install.open")}</span>
      <KeylineIcon icon={SquareArrowOutUpRight} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </a>
  );
}

/** Opens its Compose file. A service is the whole box's, so only an
 *  administrator changes one. */
export function DeployedEdit({ row, admin, disabled }: { row: Deployed; admin: boolean; disabled: boolean }) {
  const t = useT();
  if (disabled || row.state === "removing" || (row.kind === "service" && !admin)) return null;
  return (
    <Link
      to={composeHref(row)}
      aria-label={t("compose.editLabel", { name: row.name })}
      title={t("compose.edit")}
      className={buttonVariants({ size: "sm", variant: row.state === "failed" ? "secondary" : "ghost" })}
    >
      <KeylineIcon icon={Pen} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <span className="max-sm:sr-only">{t("compose.edit")}</span>
    </Link>
  );
}

/** Pins it to the sidebar (lib/pins.ts), or takes the pin off. */
export function DeployedPin({ row }: { row: Deployed }) {
  const t = useT();
  const state = usePins();
  const { busy, save } = useSavePins();
  if (state.status !== "ready") return null;
  const pin = pinOf(row);
  const pinned = isPinned(state.pins, pin);
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-pressed={pinned}
      aria-label={t(pinned ? "pins.unpin" : "pins.pin", { name: row.name })}
      title={t(pinned ? "pins.menu.unpin" : "pins.menu.pin")}
      disabled={busy || (!pinned && state.pins.length >= state.limit)}
      onClick={() => void save(toggled(state.pins, pin))}
      className={pinned ? "text-accent" : undefined}
    >
      <KeylineIcon icon={pinned ? PinOff : PinIcon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );
}
