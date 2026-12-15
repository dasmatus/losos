/* The one strip above the page. Every control is here once, with no tabs:
 * the history and find, the text's marks, the blocks, the Insert menu and
 * the page. What a strip has no room for lives in the command palette, which
 * lists all of it while the document is open (strip-actions.ts). */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { SLIDE_LAYOUTS } from "@/mdx/schema";
import { setSlideLayout, setStyle, styleAt } from "./commands";
import type { Kind } from "./new";
import { insertItems } from "./strip-inserts";
import { stripGroups, type StripAction, type StripContext } from "./strip-actions";
import { useStripPalette } from "./strip-palette";
import { STEP } from "./sync";
import { ArrowDown, File, Minus, Plus } from "@keyline-icons/react";

export type { Kind };

export const STYLES: ReadonlyArray<readonly [number, MessageKey]> = [
  [0, "office.style.normal"],
  [1, "office.style.heading1"],
  [2, "office.style.heading2"],
  [3, "office.style.heading3"],
  [4, "office.md.heading4"],
];

export interface StripProps extends Omit<StripContext, "t"> {
  disabled: boolean;
  me: string;
  onPicture: () => void;
  onPageSetup: () => void;
  zoom: number;
  onZoom: (zoom: number) => void;
  layout: string | null;
}

export function Strip(props: StripProps) {
  const { view, state, kind, disabled, zoom, onZoom } = props;
  const t = useT();
  const off = disabled || view === null || state === null;
  const groups = stripGroups({ ...props, t });
  const inserts = insertItems({ view, kind, me: props.me, t, onPicture: props.onPicture });
  useStripPalette({ groups, inserts, props, t });
  const dispatch = (cmd: import("prosemirror-state").Command) => {
    if (view === null) return;
    cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    view.focus();
  };
  const zoomBy = (by: number) => onZoom(Math.min(2, Math.max(0.5, Math.round((zoom + by) * 10) / 10)));

  return (
    <div
      role="toolbar"
      aria-label={t("office.toolbar")}
      className="paper-strip flex min-h-11 shrink-0 flex-wrap items-center gap-x-0.5 gap-y-1 border-b border-hair bg-surface px-2 py-1.5 sm:px-3"
      data-testid="paper-toolbar"
    >
      {groups.map((group, at) => {
        const shown = group.filter((a) => a.hidden !== true && a.paletteOnly !== true);
        if (shown.length === 0) return null;
        return (
          <React.Fragment key={at}>
            {at > 0 && <Rule />}
            {at === 2 && (
              <NativeSelect
                aria-label={t("office.tool.style")}
                className="mr-1 w-36 [&_select]:h-8"
                value={String(state === null ? 0 : styleAt(state))}
                disabled={off}
                data-testid="paper-style"
                onChange={(e) => dispatch(setStyle(Number(e.target.value)))}
              >
                {STYLES.map(([level, key]) => (
                  <NativeSelectOption key={level} value={String(level)}>
                    {t(key)}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
            )}
            {shown.map((a) => (
              <Tool key={a.id} action={a} off={off} />
            ))}
          </React.Fragment>
        );
      })}
      <Rule />
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button variant="ghost" size="sm" disabled={off} data-testid="paper-insert" onMouseDown={(e) => e.preventDefault()} />}>
          <KeylineIcon icon={Plus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("paper.insert")}
          <KeylineIcon icon={ArrowDown} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent
          className="max-h-[70dvh] overflow-y-auto"
          // An insert puts the cursor in the page; closing the menu must not
          // take it back to this button, or the next keys press it.
          finalFocus={(type) => {
            const a = document.activeElement;
            if (a !== null && a !== document.body && a.closest("[data-slot=dropdown-menu-content]") === null) return false;
            return type === "keyboard" || view === null ? true : view.dom;
          }}
        >
          {inserts.map((i) => (
            <React.Fragment key={i.id}>
              <DropdownMenuItem data-insert={i.id} onClick={i.run}>
                {t(i.label)}
              </DropdownMenuItem>
              {i.sep && <DropdownMenuSeparator />}
            </React.Fragment>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
      {kind === "slides" ? (
        <NativeSelect
          aria-label={t("paper.field.layout")}
          className="w-36 [&_select]:h-8"
          value={props.layout ?? "content"}
          disabled={off}
          data-testid="paper-layout"
          onChange={(e) => dispatch(setSlideLayout(e.target.value))}
        >
          {SLIDE_LAYOUTS.map((value) => (
            <NativeSelectOption key={value} value={value}>
              {t(`paper.layout.${value}` as MessageKey)}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      ) : (
        kind === "paper" && (
          <Button variant="ghost" size="sm" disabled={off} onClick={props.onPageSetup} data-action="pageSetup">
            <KeylineIcon icon={File} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <span className="max-md:sr-only">{t("paper.pageSetup")}</span>
          </Button>
        )
      )}
      <span className="ml-auto flex items-center">
        <Tool action={{ id: "zoomOut", label: t("office.zoomOut"), icon: Minus, enabled: zoom > 0.5, run: () => zoomBy(-0.1) }} off={false} />
        <Button variant="ghost" size="sm" className="min-w-14 tabular-nums" aria-label={t("paper.zoom.reset")} onClick={() => onZoom(1)} data-action="fit" data-testid="paper-zoom-value">
          {Math.round(zoom * 100)}%
        </Button>
        <Tool action={{ id: "zoomIn", label: t("office.zoomIn"), icon: Plus, enabled: zoom < 2, run: () => zoomBy(0.1) }} off={false} />
      </span>
    </div>
  );
}

function Tool({ action, off }: { action: StripAction; off: boolean }) {
  const { id, label, icon, keys, pressed, enabled = true, run } = action;
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            aria-pressed={pressed}
            aria-keyshortcuts={keys?.replace(/ /g, "+").replace("Ctrl", "Control")}
            data-action={id}
            disabled={off || !enabled}
            className={cn("size-7", pressed && "bg-accent-wash text-accent hover:bg-accent-wash")}
            // Keep the page's selection: the button acts on it.
            onMouseDown={(e) => e.preventDefault()}
            onClick={run}
          />
        }
      >
        <KeylineIcon icon={icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </TooltipTrigger>
      <TooltipContent side="bottom">
        {label}
        {keys !== undefined && <span className="ml-2 text-faint">{keys}</span>}
      </TooltipContent>
    </Tooltip>
  );
}

function Rule() {
  return <span aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-line" />;
}
