import * as React from "react";
import { createPortal } from "react-dom";
import { Glyph } from "@/components/sidebar-glyph";
import { SidebarMenuButton } from "@/components/ui/sidebar";
import { useT } from "@/lib/i18n-react";
import type { IconComponent } from "@/lib/icon";
import { useSiteGo } from "@/lib/site";
import { usePointerWithin } from "@/lib/use-pointer-within";
import type { StoreView } from "@/store/views";

/** Which flyout is open: one at a time. */
export const RailFlyoutOpen = React.createContext<{
  id: string | null;
  setId: (id: string | null) => void;
}>({ id: null, setId: () => {} });

/** An entry with more under it on the collapsed rail: pointing at its icon
 *  opens a menu of destinations, or `children` in their place. */
export function RailFlyout({
  label,
  icon,
  active,
  destinations,
  testId,
  children,
}: {
  label: string;
  icon: IconComponent;
  active: boolean;
  destinations: readonly { key: string; to: string; label: string; icon: IconComponent; view?: StoreView }[];
  testId: string;
  children?: React.ReactNode;
}) {
  const t = useT();
  const go = useSiteGo();
  const flyout = React.useContext(RailFlyoutOpen);
  const flyoutRef = React.useRef(flyout);
  flyoutRef.current = flyout;
  const [trigger, setTrigger] = React.useState<HTMLDivElement | null>(null);
  const [menu, setMenu] = React.useState<HTMLDivElement | null>(null);
  const hideTimer = React.useRef<number>(0);
  const open = flyout.id === testId;
  const [box, setBox] = React.useState<DOMRect | null>(null);

  const show = (): void => {
    window.clearTimeout(hideTimer.current);
    flyout.setId(testId);
  };
  const hideSoon = (): void => {
    window.clearTimeout(hideTimer.current);
    hideTimer.current = window.setTimeout(() => {
      if (flyoutRef.current.id === testId) flyoutRef.current.setId(null);
    }, 120);
  };
  usePointerWithin(trigger, show, hideSoon);
  usePointerWithin(menu, show, hideSoon);

  React.useLayoutEffect(() => {
    if (!open) return;
    setBox(trigger?.getBoundingClientRect() ?? null);
  }, [open, trigger]);
  React.useEffect(() => () => window.clearTimeout(hideTimer.current), []);
  React.useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === "Escape") flyout.setId(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, flyout]);

  return (
    <div ref={setTrigger} className="flex w-full justify-center" onFocus={show}>
      <SidebarMenuButton isActive={active} aria-haspopup={children === undefined ? "menu" : "dialog"} aria-expanded={open} aria-label={label} data-testid={testId}>
        <Glyph icon={icon} active={active} />
        <span className="sr-only">{label}</span>
      </SidebarMenuButton>
      {open &&
        box !== null &&
        createPortal(
          <div
            ref={setMenu}
            role={children === undefined ? "menu" : "dialog"}
            aria-label={t("shell.nav.subEntries", { name: label })}
            data-testid={`${testId}-menu`}
            data-slot="dropdown-menu-content"
            className="fixed z-50 max-h-[min(28rem,calc(100vh-2rem))] min-w-[12rem] overflow-y-auto rounded-card border border-line bg-surface p-1 text-[13px] text-ink shadow-pop outline-none"
            style={{ left: box.right + 8, top: `max(8px, min(${box.top}px, 100dvh - ${children === undefined ? "16px" : "29rem"}))` }}
          >
            {children ?? (
              <>
                <div className="px-2.5 pt-1.5 pb-1 text-[11px] font-semibold tracking-[0.07em] text-muted uppercase">
                  {t("shell.nav.subEntries", { name: label })}
                </div>
                {destinations.map((destination) => (
                  <button
                    key={destination.key}
                    type="button"
                    role="menuitem"
                    className="flex w-full cursor-default items-center gap-2 rounded-control px-2.5 py-1.5 text-left outline-none select-none hover:bg-sunk"
                    data-view={destination.view}
                    data-href={destination.to}
                    onClick={() => {
                      flyout.setId(null);
                      go(destination.to);
                    }}
                  >
                    <Glyph icon={destination.icon} />
                    {destination.label}
                  </button>
                ))}
              </>
            )}
          </div>,
          document.body,
        )}
    </div>
  );
}
