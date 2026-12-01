/* The Apple-platform phone bottom bar.
 *
 * ONE bar. Animate UI's `BottomNavigation` supplies the behavior: controlled
 * selection, `scrollBehavior="minimize"`, label folding, press scale,
 * `aria-current="page"` and reduced-motion fallbacks. The surface and the
 * active pill are Opaline liquid glass (vendored `./opaline/`); Safari and
 * Firefox get Opaline's documented frosted fallback, Chromium refracts.
 *
 * Everything the existing bar does is preserved: the same tabs and icons,
 * the More button that raises the sidebar sheet, the wizard-preview portal
 * through `BottomNavHost`, `data-slot="bottom-nav"`, safe-area padding and
 * the `--bottom-nav` shell pad. The platform picks this bar; the viewport
 * decides whether there is one at all, so it draws only on phone-sized
 * viewports, just like `bottom-nav.tsx`. No inline `style`: the vendored glass
 * uses CSSOM (`setCssVar`).
 */

import * as React from "react";
import { createPortal } from "react-dom";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import { Menu01Icon } from "@hugeicons/core-free-icons";
import {
  BottomNavigation,
  BottomNavigationItem,
  BottomNavigationLabel,
} from "@animate-ui/react/primitives/bottom-navigation";
import { useSidebar } from "@/components/ui/sidebar";
import { useSiteLink } from "@/lib/site";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { LiquidGlass, LiquidGlassProvider } from "@/components/ui/opaline/liquid-glass";
import { BottomNavHost, type BottomNavTab } from "./bottom-nav";

const TAB = cn(
  "group/tab relative z-10 flex h-14 min-w-0 flex-col items-center justify-center gap-1 rounded-full text-muted",
  "transition-[color,background-color] duration-150 ease-snap",
  "data-[state=active]:bg-(--glass-highlight) data-[state=active]:text-ink",
  "data-[minimized]:h-12",
  "focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent",
);

function Glyph({ icon }: { icon: IconSvgElement }) {
  return (
    <HugeiconsIcon
      icon={icon}
      size={20}
      strokeWidth={1.5}
      color="currentColor"
      aria-hidden="true"
      className="relative"
    />
  );
}

function TabContent({ icon, label }: { icon: IconSvgElement; label: string }) {
  return (
    <>
      <Glyph icon={icon} />
      <BottomNavigationLabel
        className="max-w-full truncate px-1 text-[11px] leading-none font-medium"
        show="always"
      >
        {label}
      </BottomNavigationLabel>
    </>
  );
}

function AppleTab({
  tab,
  to,
  active,
}: {
  tab: BottomNavTab;
  to: string;
  active: boolean;
}) {
  const link = useSiteLink();
  const { openMobile } = useSidebar();
  return (
    <BottomNavigationItem
      value={tab.key}
      asChild
      data-active={active && !openMobile ? "" : undefined}
    >
      {link(to, {
        "data-active": active ? "" : undefined,
        className: cn(TAB, "flex-1"),
        children: <TabContent icon={tab.icon} label={tab.label} />,
      })}
    </BottomNavigationItem>
  );
}

export function AppleBottomNav({ label, tabs }: { label: string; tabs: readonly BottomNavTab[] }) {
  const t = useT();
  const host = React.useContext(BottomNavHost);
  const { isMobile, openMobile, setOpenMobile } = useSidebar();

  const activeKey = tabs.find((tab) => tab.active)?.key;
  const [selected, setSelected] = React.useState<string | undefined>(activeKey);
  React.useEffect(() => {
    setSelected(activeKey);
  }, [activeKey]);

  // More is lit while its sheet is up, and while the page is one the tabs do
  // not name. (Same rule as the existing bar.)
  const moreActive = openMobile || !tabs.some((tab) => tab.active);

  // A large iPad or Safari window is an Apple platform, but it has the
  // sidebar already: the bar belongs only where the sidebar is a sheet. This
  // is the same gate bottom-nav.tsx applies, so neither bar can cover a
  // desktop page just because of the platform.
  if (!isMobile) return null;

  return createPortal(
    <LiquidGlassProvider
      ior={1.5}
      surface="squircle"
      thickness={1.4}
      blur={8}
      refraction={0}
      saturation={1.6}
      dispersion={0.12}
      specular={0.2}
      lightAngle={-60}
      variant="frosted"
      shadow
    >
      <LiquidGlass
        className={cn(
          "apple-bottom-nav fixed inset-x-0 bottom-0 z-40 mx-auto w-full max-w-lg",
          "rounded-t-[22px] rounded-b-none",
          "px-1 pb-[env(safe-area-inset-bottom,0px)]",
        )}
      >
        <BottomNavigation
          data-slot="bottom-nav"
          aria-label={label}
          value={selected ?? activeKey}
          onValueChange={setSelected}
          scrollBehavior="minimize"
          className="relative flex w-full items-stretch gap-1 px-1 py-1"
        >
          {tabs.map((tab) => (
            <AppleTab key={tab.key} tab={tab} to={tab.to} active={tab.active} />
          ))}
          <button
            type="button"
            aria-haspopup="dialog"
            aria-expanded={openMobile}
            data-active={moreActive ? "" : undefined}
            onClick={() => setOpenMobile(!openMobile)}
            className={cn(TAB, "apple-more z-10 w-14 shrink-0")}
          >
            <Glyph icon={Menu01Icon} />
            <span className="max-w-full truncate px-1 text-[11px] leading-none font-medium">
              {t("ui.bottomNav.more")}
            </span>
          </button>
        </BottomNavigation>
      </LiquidGlass>
    </LiquidGlassProvider>,
    host ?? document.body,
  );
}
