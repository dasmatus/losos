import * as React from "react";
import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { cva, type VariantProps } from "class-variance-authority";
import { KeylineIcon } from "@/lib/icon";

import { Drawer, DrawerContent, DrawerDescription, DrawerTitle } from "@/components/ui/drawer";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";
import { LiquidGlass } from "@/components/ui/opaline/liquid-glass";
import { PanelLeft } from "@keyline-icons/react";

/* shadcn/ui's Sidebar from its base registry (Base UI), on the LosOS tokens
 * and the appliance CSP.
 *
 * The parts, their names and their behaviour are shadcn's: SidebarProvider
 * (state, Ctrl/Cmd+B, the two widths as --sidebar-width and
 * --sidebar-width-icon), Sidebar with `collapsible="icon"` (the panel
 * narrows to a rail of icons and each entry's name moves into a Tooltip),
 * SidebarMenuButton/SidebarMenuSubButton/SidebarMenuAction with Base UI's
 * `render` prop (so a route <Link> takes the entry's look and behaviour),
 * Collapsible sub-menus, and on a phone a sheet, which here rises from the
 * bottom (components/ui/drawer.tsx) where shadcn's slides in from the left.
 * All of it is Base UI, which positions, measures and locks scroll through
 * CSSOM writes the admin CSP allows and never injects a <style> element,
 * which it refuses; the widths reach the page the same way, as a React
 * style prop.
 *
 * What is LosOS rather than shadcn, each for a reason:
 *   - The panel is the recessed box (--sunk, a hairline) and runs the whole
 *     height of the window, flush with its left edge: the shape of
 *     sidebar-10, a frame for the app rather than a card in the page. It is
 *     sticky, so the document keeps scrolling and a page sized in dvh still
 *     gets the whole window under it.
 *   - A selected entry is FILLED with the accent and its text is --surface,
 *     the macOS System Settings look, and every entry starts with a small
 *     glyph tile (SidebarMenuIcon).
 *   - The expanded/collapsed choice is kept in localStorage, not a cookie:
 *     there is no server render to read it. A browser that refuses storage
 *     gets the default every time, which is fine. */

const SIDEBAR_WIDTH = "15rem";
const SIDEBAR_WIDTH_ICON = "3.25rem";
const SIDEBAR_KEYBOARD_SHORTCUT = "b";
const STORAGE_KEY = "losos-sidebar";
const MOBILE_QUERY = "(max-width: 767px)";
/* Foldables keep the side panel. A foldable held like a book reports two
 * viewport segments side by side (the Viewport Segments API): the panel
 * takes the left one and the page the right (index.css). Unfolded flat, its
 * inner screen is one near-square segment about 700 px wide, which is a
 * tablet, not a phone. A browser without the API matches neither query
 * about segments, so a phone stays a phone. */
const TWO_SEGMENTS_QUERY = "(horizontal-viewport-segments: 2)";
const OPEN_FOLD_QUERY = "(min-width: 600px) and (min-aspect-ratio: 4/5) and (max-aspect-ratio: 5/4)";
const LAYOUT_QUERIES = [MOBILE_QUERY, TWO_SEGMENTS_QUERY, OPEN_FOLD_QUERY] as const;

/** The phone layout (bottom bar, panel as a sheet): a narrow window that is
 *  neither spread over a fold nor an unfolded foldable's inner screen. */
export function phoneLayout(matches: (query: string) => boolean): boolean {
  return matches(MOBILE_QUERY) && !matches(TWO_SEGMENTS_QUERY) && !matches(OPEN_FOLD_QUERY);
}

type SidebarState = "expanded" | "collapsed";

interface SidebarContextValue {
  state: SidebarState;
  open: boolean;
  setOpen: (open: boolean) => void;
  isMobile: boolean;
  openMobile: boolean;
  setOpenMobile: (open: boolean) => void;
  toggleSidebar: () => void;
}

const SidebarContext = React.createContext<SidebarContextValue | null>(null);

export function useSidebar(): SidebarContextValue {
  const context = React.useContext(SidebarContext);
  if (context === null) throw new Error("useSidebar must be used inside <SidebarProvider>");
  return context;
}

function readStored(fallback: boolean): boolean {
  try {
    const value = window.localStorage.getItem(STORAGE_KEY);
    return value === null ? fallback : value === "expanded";
  } catch {
    return fallback;
  }
}

function useIsMobile(): boolean {
  return React.useSyncExternalStore(
    (listener) => {
      const queries = LAYOUT_QUERIES.map((query) => window.matchMedia(query));
      for (const query of queries) query.addEventListener("change", listener);
      return () => {
        for (const query of queries) query.removeEventListener("change", listener);
      };
    },
    () => phoneLayout((query) => window.matchMedia(query).matches),
    () => false,
  );
}

function SidebarProvider({
  defaultOpen = true,
  className,
  style,
  children,
  ...props
}: React.ComponentProps<"div"> & { defaultOpen?: boolean }) {
  const isMobile = useIsMobile();
  const [open, setOpenState] = React.useState(() => readStored(defaultOpen));
  const [openMobile, setOpenMobile] = React.useState(false);

  const setOpen = React.useCallback((next: boolean) => {
    setOpenState(next);
    try {
      window.localStorage.setItem(STORAGE_KEY, next ? "expanded" : "collapsed");
    } catch {
      // Storage refused: the choice lasts as long as the page.
    }
  }, []);

  const toggleSidebar = React.useCallback(() => {
    if (isMobile) setOpenMobile((current) => !current);
    else setOpen(!open);
  }, [isMobile, open, setOpen]);

  // shadcn's shortcut: Ctrl+B, or Cmd+B on a Mac.
  React.useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (
        event.key.toLowerCase() === SIDEBAR_KEYBOARD_SHORTCUT &&
        (event.metaKey || event.ctrlKey) &&
        !event.altKey
      ) {
        event.preventDefault();
        toggleSidebar();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [toggleSidebar]);

  const value = React.useMemo<SidebarContextValue>(
    () => ({
      state: open ? "expanded" : "collapsed",
      open,
      setOpen,
      isMobile,
      openMobile,
      setOpenMobile,
      toggleSidebar,
    }),
    [open, setOpen, isMobile, openMobile, toggleSidebar],
  );

  return (
    <SidebarContext.Provider value={value}>
      <TooltipProvider>
        <div
          data-slot="sidebar-wrapper"
          // A CSSOM write (React sets each property on element.style), which
          // style-src 'self' allows; a style="" attribute would be refused.
          style={
            {
              "--sidebar-width": SIDEBAR_WIDTH,
              "--sidebar-width-icon": SIDEBAR_WIDTH_ICON,
              ...style,
            } as React.CSSProperties
          }
          className={cn("group/sidebar-wrapper", className)}
          {...props}
        >
          {children}
        </div>
      </TooltipProvider>
    </SidebarContext.Provider>
  );
}

/* The panel. `collapsible="icon"` lets it narrow to the rail; "none" pins it
 * open. Rendered as <nav> because every entry in it is a destination. On a
 * phone the same children go into a sheet from the bottom, opened by the
 * bottom bar's More (components/ui/bottom-nav.tsx); `mobileTitle` names
 * that sheet. */
function Sidebar({
  collapsible = "icon",
  mobileTitle,
  mobileDescription,
  mobileActions,
  closeLabel,
  glass = false,
  className,
  children,
  ...props
}: React.ComponentProps<"nav"> & {
  collapsible?: "icon" | "none";
  mobileTitle: string;
  mobileDescription?: string;
  /** Buttons on the phone sheet's title row, before its close button. */
  mobileActions?: React.ReactNode;
  closeLabel: string;
  /** An Opaline glass surface instead of the recessed box (desktop only;
   *  the mobile sheet keeps its own look). */
  glass?: boolean;
}) {
  const { state, isMobile, openMobile, setOpenMobile } = useSidebar();

  if (isMobile) {
    return (
      <Drawer open={openMobile} onOpenChange={setOpenMobile}>
        <DrawerContent closeLabel={closeLabel} data-sidebar="sidebar" data-mobile="true">
          {/* The sheet's name on the close button's row, with the page's own
              buttons for the sheet (the admin page's search) beside it. */}
          <div className="flex h-8 shrink-0 items-center gap-1.5 pr-10 pl-2">
            <DrawerTitle className="min-w-0 flex-1 truncate">{mobileTitle}</DrawerTitle>
            {mobileActions}
          </div>
          {mobileDescription !== undefined && <DrawerDescription className="sr-only">{mobileDescription}</DrawerDescription>}
          <nav
            data-slot="sidebar"
            data-state="expanded"
            data-collapsible=""
            className={cn("group/sidebar flex min-h-0 flex-1 flex-col", className)}
            {...props}
          >
            {children}
          </nav>
        </DrawerContent>
      </Drawer>
    );
  }

  const rail = collapsible === "icon" && state === "collapsed";
  return (
    <nav
      data-slot="sidebar"
      data-state={state}
      data-collapsible={rail ? "icon" : ""}
      className={cn(
        "group/sidebar sticky top-0 flex h-dvh w-(--sidebar-width) shrink-0 flex-col self-start",
        // `glass` swaps the recessed box for an Opaline liquid-glass surface
        // (components/ui/opaline). `sticky` above already positions the
        // panel, so no `relative` is added here: twMerge would drop `sticky`
        // and the sidebar would scroll away on long pages.
        glass ? "border-r border-line" : "border-r border-line bg-sunk/90 backdrop-blur-sm",
        "overflow-hidden transition-[width] duration-200 ease-out",
        "data-[collapsible=icon]:w-(--sidebar-width-icon)",
        className,
      )}
      {...props}
    >
      {/* The content sits inside the glass, not beside it: a sibling glass
          layer covers the whole panel and swallows clicks meant for the
          header's search and collapse buttons. Its own layers are
          pointer-events-none, so entries inside stay interactive. */}
      {glass ? (
        <LiquidGlass className="flex min-h-0 w-full flex-1 flex-col">{children}</LiquidGlass>
      ) : (
        children
      )}
    </nav>
  );
}

function SidebarTrigger({ className, label, onClick, ...props }: React.ComponentProps<"button"> & { label: string }) {
  const { toggleSidebar, state, isMobile, openMobile } = useSidebar();
  const expanded = isMobile ? openMobile : state === "expanded";
  return (
    <button
      type="button"
      data-slot="sidebar-trigger"
      aria-label={label}
      title={label}
      aria-expanded={expanded}
      onClick={(event) => {
        onClick?.(event);
        toggleSidebar();
      }}
      className={cn(
        "flex size-8 shrink-0 items-center justify-center rounded-control text-muted",
        "transition-colors duration-150 hover:bg-surface hover:text-ink",
        "focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
        className,
      )}
      {...props}
    >
      <KeylineIcon icon={PanelLeft} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </button>
  );
}

function SidebarHeader({ className, ...props }: React.ComponentProps<"header">) {
  return (
    <header
      data-slot="sidebar-header"
      className={cn("flex shrink-0 flex-col gap-2 px-2 pt-2", className)}
      {...props}
    />
  );
}

function SidebarContent({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="sidebar-content"
      className={cn(
        "flex min-h-0 flex-1 flex-col gap-1 overflow-x-hidden overflow-y-auto px-2 py-2",
        className,
      )}
      {...props}
    />
  );
}

/* The foot of the panel, out of the rail's way: sidebar-10 puts the person
 * there, LosOS Cloud puts the used and free space above them. */
function SidebarFooter({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="sidebar-footer"
      className={cn("mt-auto flex shrink-0 flex-col gap-2 border-t border-line/70 p-2", className)}
      {...props}
    />
  );
}

function SidebarGroup({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="sidebar-group" className={cn("flex min-w-0 flex-col", className)} {...props} />;
}

function SidebarGroupLabel({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="sidebar-group-label"
      className={cn(
        "px-2 pt-1 pb-1.5 text-[11.5px] font-medium tracking-wide text-faint",
        "group-data-[collapsible=icon]/sidebar:sr-only",
        className,
      )}
      {...props}
    />
  );
}

function SidebarMenu({ className, ...props }: React.ComponentProps<"ul">) {
  return (
    <ul
      data-slot="sidebar-menu"
      className={cn("flex min-w-0 flex-col gap-0.5 group-data-[collapsible=icon]/sidebar:items-center", className)}
      {...props}
    />
  );
}

function SidebarMenuItem({ className, ...props }: React.ComponentProps<"li">) {
  return <li data-slot="sidebar-menu-item" className={cn("group/menu-item relative", className)} {...props} />;
}

const sidebarMenuButtonVariants = cva(
  cn(
    "peer/menu-button flex w-full min-w-0 items-center gap-2 overflow-hidden rounded-control px-2 py-1.5 text-left",
    "text-[13px] whitespace-nowrap outline-none",
    "transition-[background-color,color,width,padding] duration-150",
    "focus-visible:ring-2 focus-visible:ring-accent/40",
    "[&>span:last-child]:truncate",
    "group-data-[collapsible=icon]/sidebar:size-9 group-data-[collapsible=icon]/sidebar:justify-center group-data-[collapsible=icon]/sidebar:px-0",
    "group-has-data-[slot=sidebar-menu-action]/menu-item:pr-8",
  ),
  {
    variants: {
      isActive: {
        true: "bg-accent font-medium text-surface",
        false: "text-ink hover:bg-surface active:bg-surface",
      },
    },
    defaultVariants: { isActive: false },
  },
);

/* An entry. A button by default; `render={<Link to=… />}` makes it a route
 * link with the same look. `tooltip` is the name shown beside the icon on
 * the rail; it never shows while the panel is expanded or on a phone. */
function SidebarMenuButton({
  render,
  isActive = false,
  tooltip,
  className,
  ...props
}: useRender.ComponentProps<"button"> &
  VariantProps<typeof sidebarMenuButtonVariants> & {
    tooltip?: React.ReactNode;
  }) {
  const { isMobile, state } = useSidebar();
  const element = useRender({
    defaultTagName: "button",
    render,
    props: mergeProps<"button">(
      {
        type: render === undefined ? "button" : undefined,
        className: cn(sidebarMenuButtonVariants({ isActive }), className),
      },
      {
        ...props,
        // Data attributes after the caller's props, so they always reflect
        // the variants the entry was drawn with.
        ...({ "data-slot": "sidebar-menu-button", "data-active": isActive ? "true" : undefined } as object),
      },
    ),
  });

  if (tooltip === undefined || tooltip === null) return element;
  return (
    <Tooltip disabled={state !== "collapsed" || isMobile}>
      <TooltipTrigger render={element} />
      <TooltipContent side="right" align="center" sideOffset={10}>
        {tooltip}
      </TooltipContent>
    </Tooltip>
  );
}

/* The rounded-square glyph tile at the start of an entry. Its fill follows
 * selection; the glyph is always currentColor. */
function SidebarMenuIcon({
  active = false,
  className,
  children,
}: {
  active?: boolean;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <span
      aria-hidden="true"
      className={cn(
        "flex size-[21px] shrink-0 items-center justify-center rounded-[6px] transition-colors duration-150",
        active ? "bg-accent-wash text-accent" : "bg-surface text-muted",
        className,
      )}
    >
      {children}
    </span>
  );
}

/* A second button on an entry (shadcn's SidebarMenuAction), at its right
 * edge, so the entry's label still navigates; used as the fold toggle of an
 * entry that is also a link. Gone on the rail. */
function SidebarMenuAction({ render, className, ...props }: useRender.ComponentProps<"button">) {
  return useRender({
    defaultTagName: "button",
    render,
    props: mergeProps<"button">(
      {
        type: render === undefined ? "button" : undefined,
        className: cn(
          "absolute top-1 right-1 flex size-6 items-center justify-center rounded-[6px]",
          "text-muted transition-[background-color,color] duration-150 hover:bg-surface hover:text-ink",
          "focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
          "peer-data-[active=true]/menu-button:text-surface peer-data-[active=true]/menu-button:hover:bg-accent-wash peer-data-[active=true]/menu-button:hover:text-accent",
          "group-data-[collapsible=icon]/sidebar:hidden",
          className,
        ),
      },
      { ...props, ...({ "data-slot": "sidebar-menu-action" } as object) },
    ),
  });
}

function SidebarMenuBadge({ className, ...props }: React.ComponentProps<"span">) {
  return (
    <span
      data-slot="sidebar-menu-badge"
      className={cn(
        "ml-auto shrink-0 rounded-[6px] bg-surface px-1.5 py-px text-[10.5px] font-medium tracking-wide text-faint",
        "group-data-[collapsible=icon]/sidebar:hidden",
        className,
      )}
      {...props}
    />
  );
}

/* Sub-entries: indented under their parent behind a hairline, shadcn's
 * look. Hidden on the rail. */
function SidebarMenuSub({ className, ...props }: React.ComponentProps<"ul">) {
  return (
    <ul
      data-slot="sidebar-menu-sub"
      className={cn(
        "mt-0.5 ml-[18px] flex min-w-0 flex-col gap-0.5 border-l border-line py-0.5 pl-2",
        "group-data-[collapsible=icon]/sidebar:hidden",
        className,
      )}
      {...props}
    />
  );
}

function SidebarMenuSubItem({ className, ...props }: React.ComponentProps<"li">) {
  return (
    <li data-slot="sidebar-menu-sub-item" className={cn("group/menu-sub-item relative", className)} {...props} />
  );
}

const sidebarMenuSubButtonVariants = cva(
  cn(
    "flex w-full min-w-0 items-center gap-2 rounded-control px-2 py-1 text-left",
    "text-[13px] whitespace-nowrap outline-none transition-colors duration-150",
    "focus-visible:ring-2 focus-visible:ring-accent/40",
  ),
  {
    variants: {
      isActive: {
        true: "bg-accent font-medium text-surface",
        false: "text-ink hover:bg-surface active:bg-surface",
      },
    },
    defaultVariants: { isActive: false },
  },
);

function SidebarMenuSubButton({
  render,
  isActive = false,
  className,
  ...props
}: useRender.ComponentProps<"button"> & VariantProps<typeof sidebarMenuSubButtonVariants>) {
  return useRender({
    defaultTagName: "button",
    render,
    props: mergeProps<"button">(
      {
        type: render === undefined ? "button" : undefined,
        className: cn(sidebarMenuSubButtonVariants({ isActive }), className),
      },
      {
        ...props,
        ...({ "data-slot": "sidebar-menu-sub-button", "data-active": isActive ? "true" : undefined } as object),
      },
    ),
  });
}

export {
  SidebarProvider,
  Sidebar,
  SidebarTrigger,
  SidebarHeader,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuItem,
  SidebarMenuButton,
  SidebarMenuIcon,
  SidebarMenuAction,
  SidebarMenuBadge,
  SidebarMenuSub,
  SidebarMenuSubItem,
  SidebarMenuSubButton,
  sidebarMenuButtonVariants,
  sidebarMenuSubButtonVariants,
};
