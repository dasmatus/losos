/* The Apple-platform phone bottom bar (src/mobile/platform.ts resolves
 * `useNativeLook().platform` to ios / macos / visionos / tv).
 *
 * ONE bar. Behavior is Animate UI (`@animate-ui/react`): `BottomNavigation`
 * gives controlled selection (`value`/`onValueChange`), a sliding
 * `BottomNavigationHighlight` spring (stiffness 300 / damping 30; bar
 * transition stiffness 300 / damping 35, the library defaults),
 * `scrollBehavior="minimize"` (shrinks to icons on scroll-down, restores on
 * scroll-up / keyboard focus / tap, `data-minimized`), label folding and
 * press-scale (`tapScale`), `aria-current="page"`, and reduced-motion
 * fallbacks (`ReducedMotionConfig` + the app's global rule). Dressed as
 * Opaline liquid glass (vendored `./opaline/`): a `LiquidGlassProvider`
 * supplies optics; the bar surface is `LiquidGlass`. Safari/Firefox get
 * Opaline's documented frosted fallback (expected on Apple); Chromium
 * renders true refraction.
 *
 * Preserves everything the existing bar does (components/ui/bottom-nav.tsx):
 * same tabs + icons, `aria-current="page"` + `data-active`, the `More`
 * button that raises the sidebar sheet, the wizard-preview portal through
 * `BottomNavHost`, `data-slot="bottom-nav"`, safe-area padding, and the
 * `--bottom-nav` CSS variable; drawn only on phone-sized viewports by the
 * caller. No inline `style`; dynamic values go through CSSOM (`setCssVar`).
 */

import * as React from "react";
import { createPortal } from "react-dom";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import { Menu01Icon } from "@hugeicons/core-free-icons";
import {
  BottomNavigation,
  BottomNavigationHighlight,
  BottomNavigationHighlightItem,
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
  "group/tab relative z-10 flex h-14 w-full min-w-0 flex-col items-center justify-center gap-1 rounded-full text-muted",
  "transition-[color] duration-150 ease-snap data-active:text-ink",
  "focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent",
);

/** Apple's sliding selection pill: Opaline liquid glass on Animate UI's
 *  spring-animated `motion-highlight` element. */
const HIGHLIGHT = cn("rounded-full bg-(--glass-highlight) [box-shadow:var(--glass-rim)] backdrop-blur-sm");

function Glyph({ icon }: { icon: IconSvgElement }) {
  return <HugeiconsIcon icon={icon} size={20} strokeWidth={1.5} color="currentColor" aria-hidden="true" className="relative" />;
}

function TabContent({ icon, label }: { icon: IconSvgElement; label: string }) {
  return (
    <>
      <Glyph icon={icon} />
      <BottomNavigationLabel className="max-w-full truncate px-1 text-[11px] leading-none font-medium" show="always">
        {label}
      </BottomNavigationLabel>
    </>
  );
}

/* `BottomNavigationHighlightItem` clones its child with extra props and
 * injects the sliding highlight; strip its injected `data-active` (and
 * `data-slot`) so `data-active` keeps the existing bar's semantics, and
 * render the injected highlight. */
/** Anchor props reduced to the ones `HTMLMotionProps<'a'>` accepts: DOM
 *  animation/drag handlers have Motion's signature here, so they are dropped. */
type SafeAnchorProps = Omit<
  React.ComponentPropsWithoutRef<"a">,
  | "href"
  | "children"
  | "onAnimationStart"
  | "onAnimationEnd"
  | "onAnimationCancel"
  | "onAnimationIteration"
  | "onDrag"
  | "onDragStart"
  | "onDragEnd"
  | "onDragEnter"
  | "onDragLeave"
  | "onDragOver"
  | "onDragExit"
  | "onDrop"
  | "onTransitionEnd"
>;

interface AppleTabProps extends SafeAnchorProps {
  tab: BottomNavTab;
  value: string;
  active: boolean;
  to: string;
  children?: React.ReactNode;
  "data-active"?: string | boolean;
}

function AppleTab({
  tab,
  value,
  active,
  to,
  children,
  "data-active": _injectedActive,
  ...rest
}: AppleTabProps) {
  const link = useSiteLink();
  const { "data-slot": _injectedSlot, ...passthrough } = rest as Record<string, unknown>;
  const anchor = link(to, {
    className: TAB,
    children: <TabContent icon={tab.icon} label={tab.label} />,
  });
  return (
    <BottomNavigationItem
      {...(passthrough as SafeAnchorProps)}
      value={value}
      asChild
      data-active={active ? "" : undefined}
    >
      {/* HighlightItem injects the sliding `motion-highlight` as child. */}
      {React.isValidElement(children) ? (
        <>
          {React.cloneElement(anchor, {}, <TabContent icon={tab.icon} label={tab.label} />)}
          {extractHighlight(children)}
        </>
      ) : (
        anchor
      )}
    </BottomNavigationItem>
  );
}

/* The injected child is a fragment: [motion-highlight, inner wrapper]. Pull
 * the `motion-highlight` element out; drop the (empty) inner wrapper. */
function extractHighlight(children: React.ReactNode): React.ReactNode {
  const found: React.ReactNode[] = [];
  React.Children.forEach(children, (child) => {
    if (React.isValidElement(child) && child.type === React.Fragment) {
      const inner = (child.props as { children?: React.ReactNode }).children;
      React.Children.forEach(inner, (c) => {
        if (React.isValidElement(c) && (c.props as { "data-slot"?: string })["data-slot"] === "motion-highlight") found.push(c);
      });
    } else if (React.isValidElement(child) && (child.props as { "data-slot"?: string })["data-slot"] === "motion-highlight") {
      found.push(child);
    }
  });
  return found;
}

export function AppleBottomNav({ label, tabs }: { label: string; tabs: readonly BottomNavTab[] }) {
  const t = useT();
  const host = React.useContext(BottomNavHost);
  const { openMobile, setOpenMobile } = useSidebar();

  const activeKey = tabs.find((tab) => tab.active)?.key;
  const [selected, setSelected] = React.useState<string | undefined>(activeKey);
  React.useEffect(() => {
    setSelected(activeKey);
  }, [activeKey]);

  // More is lit while its sheet is up, and while the page is one the tabs
  // do not name. (Same rule as the existing bar.)
  const moreActive = openMobile || !tabs.some((tab) => tab.active);

  return createPortal(
    <LiquidGlassProvider
      ior={1.5}
      surface="squircle"
      thickness={1.4}
      blur={0.5}
      saturation={1.6}
      dispersion={0.12}
      specular={0.2}
      lightAngle={-60}
      variant="clear"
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
          data-nav-impl="apple"
          aria-label={label}
          value={selected ?? activeKey}
          onValueChange={setSelected}
          scrollBehavior="minimize"
          className="relative flex w-full items-stretch gap-1 px-1 py-1"
        >
          <BottomNavigationHighlight className={HIGHLIGHT}>
            {tabs.map((tab) => (
              <BottomNavigationHighlightItem key={tab.key} value={tab.key}>
                <AppleTab tab={tab} value={tab.key} active={tab.active && !openMobile} to={tab.to} />
              </BottomNavigationHighlightItem>
            ))}
          </BottomNavigationHighlight>

          <button
            type="button"
            aria-haspopup="dialog"
            aria-expanded={openMobile}
            data-active={moreActive ? "" : undefined}
            onClick={() => setOpenMobile(!openMobile)}
            className={cn(TAB, "apple-more z-10 shrink-0")}
          >
            <TabContent icon={Menu01Icon} label={t("ui.bottomNav.more")} />
          </button>
        </BottomNavigation>
      </LiquidGlass>
    </LiquidGlassProvider>,
    host ?? document.body,
  );
}
