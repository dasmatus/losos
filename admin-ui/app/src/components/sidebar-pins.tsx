import { Pen, PinOff } from "@keyline-icons/react";
import { openInNewTab, usePinItems } from "@/components/pin-menu";
import { usePins, useSavePins } from "@/components/pins-dialog";
import { Glyph } from "@/components/sidebar-glyph";
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { contextMenu } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { stateKey } from "@/lib/deployed";
import type { Pin } from "@/lib/api";
import type { PinView } from "@/lib/pin-view";
import { pinKey } from "@/lib/pins";
import { useSiteLink } from "@/lib/site";
import { cn } from "@/lib/utils";

/** The owner's pins at the foot of the sidebar's entries. */
export function PinnedSection({
  views,
  pathname,
  rail,
  onEdit,
}: {
  views: readonly { pin: Pin; view: PinView }[];
  pathname: string;
  rail: boolean;
  onEdit: () => void;
}) {
  const t = useT();
  const { pins } = usePins();
  const { busy, save } = useSavePins();
  const items = usePinItems();
  const link = useSiteLink();
  // On the rail an empty section is nothing to point at.
  if (views.length === 0 && rail) return null;

  return (
    <SidebarGroup role="group" className="mt-2" aria-label={t("pins.title")} data-pins>
      {/* On the rail the label is gone; a hairline keeps the pins apart
          from the sections above them. */}
      <div aria-hidden="true" className="mx-2 mb-1.5 hidden h-px bg-line group-data-[collapsible=icon]/sidebar:block" />
      <div className="flex items-center group-data-[collapsible=icon]/sidebar:hidden">
        <SidebarGroupLabel className="flex-1 pb-1">{t("pins.title")}</SidebarGroupLabel>
        <button
          type="button"
          onClick={onEdit}
          aria-label={t("pins.edit")}
          title={t("pins.edit")}
          className={cn(
            "mr-1 flex size-6 items-center justify-center rounded-[6px] text-faint",
            "transition-[background-color,color] duration-150 hover:bg-surface hover:text-ink",
            "focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
          )}
        >
          <KeylineIcon icon={Pen} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </button>
      </div>
      {views.length === 0 ? (
        <button
          type="button"
          onClick={onEdit}
          className={cn(
            "mx-1 rounded-control border border-dashed border-line px-2.5 py-2 text-left",
            "text-[12.5px] leading-snug text-muted transition-colors duration-150 hover:border-accent/45 hover:text-ink",
          )}
        >
          {t("pins.empty")}
        </button>
      ) : (
        <SidebarMenu>
          {views.map(({ pin, view }) => {
            const name = view.labelKey !== null ? t(view.labelKey) : view.label;
            const active = view.inApp && pathname === view.href;
            // An app or a service that is not running says so on its pin.
            const state = view.state === undefined ? null : t(stateKey(view.state));
            const detail = state ?? view.detail;
            const tip = detail === null ? name : `${name} · ${detail}`;
            return (
              <SidebarMenuItem
                key={view.key}
                ref={contextMenu(() => ({ label: name, sections: [[items.newTab(() => openInNewTab(view.href))], [items.pin(pin)]] }))}
              >
                  <SidebarMenuButton
                    isActive={active}
                    tooltip={tip}
                    render={
                      view.inApp ? (
                        link(view.href, {
                          "aria-current": active ? "page" : undefined,
                          title: state === null ? undefined : tip,
                          ...(view.fileType !== undefined ? { "data-file-type": view.fileType } : {}),
                        })
                      ) : (
                        <a
                          href={view.href}
                          title={tip}
                          {...(view.fileType !== undefined ? { "data-file-type": view.fileType } : {})}
                          {...(view.newTab ? { target: "_blank", rel: "noreferrer noopener" } : {})}
                        />
                      )
                    }
                  >
                    <Glyph icon={view.icon} active={active} />
                    <span className="group-data-[collapsible=icon]/sidebar:sr-only">{name}</span>
                    {state !== null && (
                      <span className="ml-auto flex" data-pin-state={view.state}>
                        <span className="sr-only">{state}</span>
                        <span aria-hidden="true" className={cn("size-1.5 rounded-full", view.state === "failed" ? "bg-crit" : "bg-warn")} />
                      </span>
                    )}
                  </SidebarMenuButton>
                <SidebarMenuAction
                  aria-label={t("pins.unpin", { name })}
                  disabled={busy}
                  onClick={() => void save(pins.filter((pin) => pinKey(pin) !== view.key))}
                  className="opacity-0 group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 max-md:opacity-100"
                >
                  <KeylineIcon icon={PinOff} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                </SidebarMenuAction>
              </SidebarMenuItem>
            );
          })}
        </SidebarMenu>
      )}
    </SidebarGroup>
  );
}
