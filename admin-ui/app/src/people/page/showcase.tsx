import * as React from "react";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ArrowDown, ArrowUp, EyeOff } from "@keyline-icons/react";
import type { Showcase } from "./api";

/** What the owner of the page does to one part while arranging it. Left
 *  out for everyone else, and while the page is only read. */
export interface Arranging {
  up: (() => void) | undefined;
  down: (() => void) | undefined;
  hide: () => void;
  busy: boolean;
}

/** A small button of an arranging bar, named for the thing it moves. */
export function MoveButton({
  icon,
  label,
  onPress,
  busy,
}: {
  icon: IconComponent;
  label: string;
  onPress: (() => void) | undefined;
  busy: boolean;
}) {
  return (
    <Button variant="ghost" size="icon-sm" aria-label={label} title={label} disabled={busy || onPress === undefined} onClick={onPress}>
      <KeylineIcon icon={icon} size={15} aria-hidden="true" />
    </Button>
  );
}

/** One part of a profile page: a titled card, with its own controls on the
 *  right while the page is being arranged. */
export function ShowcaseCard({
  id,
  icon,
  title,
  arranging,
  action,
  children,
}: {
  id: Showcase;
  icon: IconComponent;
  title: string;
  arranging: Arranging | undefined;
  action?: React.ReactNode;
  children: React.ReactNode;
}) {
  const t = useT();
  const heading = React.useId();
  return (
    <Card role="region" aria-labelledby={heading} data-testid={`showcase-${id}`} className="min-w-0 overflow-hidden">
      <div className="flex min-h-12 items-center gap-2 border-b border-hair py-1.5 pr-2 pl-4">
        <KeylineIcon icon={icon} size={16} className="shrink-0 text-person" aria-hidden="true" />
        <h2 id={heading} className="min-w-0 flex-1 truncate text-[14px] font-semibold text-ink">
          {title}
        </h2>
        {action}
        {arranging !== undefined && (
          <div role="group" aria-label={t("profile.page.arrange", { part: title })} className="flex shrink-0">
            <MoveButton icon={ArrowUp} label={t("profile.page.up", { part: title })} onPress={arranging.up} busy={arranging.busy} />
            <MoveButton icon={ArrowDown} label={t("profile.page.down", { part: title })} onPress={arranging.down} busy={arranging.busy} />
            <MoveButton icon={EyeOff} label={t("profile.page.hide", { part: title })} onPress={arranging.hide} busy={arranging.busy} />
          </div>
        )}
      </div>
      {children}
    </Card>
  );
}
