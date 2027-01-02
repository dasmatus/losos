import * as React from "react";
import { Accordion as AccordionPrimitive } from "@base-ui/react/accordion";
import { AccordionContent, AccordionTrigger } from "@/components/ui/accordion";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { FoldsContext, type Folds } from "@/components/ui/folds-context";

/* A settings page as an accordion: every titled `PaneSection` (rows.tsx)
 * under a `PaneFolds` is one fold, its group title the trigger and its
 * groups the panel. shadcn's Accordion on Base UI (components/ui/
 * accordion.tsx), which passes the admin CSP.
 *
 * The first fold a page draws starts open and the rest start folded, so a
 * long page reads as its list of headings. "Open all" opens every fold and
 * is remembered in this browser (`losos-settings-folds`) for every page
 * until "Close all". A folded panel is `hidden="until-found"`, so the
 * browser's find in page still reaches a setting inside and opens its fold,
 * and a link to an element's id inside a fold opens it too. */

enum Stored {
  Key = "losos-settings-folds",
  AllOpen = "open",
}

function readAllOpen(): boolean {
  try {
    return localStorage.getItem(Stored.Key) === Stored.AllOpen;
  } catch {
    return false;
  }
}

function writeAllOpen(allOpen: boolean) {
  try {
    if (allOpen) localStorage.setItem(Stored.Key, Stored.AllOpen);
    else localStorage.removeItem(Stored.Key);
  } catch {
    // Private windows may refuse storage; the folds still work.
  }
}

/** The folds of one page. Key it on the page so each page starts afresh. */
export function PaneFolds({ children, className }: { children: React.ReactNode; className?: string }) {
  const t = useT();
  const [seen, setSeen] = React.useState<string[]>([]);
  const [open, setOpen] = React.useState<string[]>([]);
  const allOpen = React.useRef(readAllOpen());

  const folds = React.useMemo<Folds>(
    () => ({
      register(value, closed = false) {
        setSeen((was) => {
          if (was.includes(value)) return was;
          // The first fold of the page, or every fold once "Open all" was chosen.
          if ((was.length === 0 && !closed) || allOpen.current) setOpen((o) => (o.includes(value) ? o : [...o, value]));
          return [...was, value];
        });
        return () => setSeen((was) => was.filter((v) => v !== value));
      },
      reveal(value) {
        setOpen((o) => (o.includes(value) ? o : [...o, value]));
      },
    }),
    [],
  );

  const everyOpen = seen.length > 0 && seen.every((v) => open.includes(v));
  const toggleAll = () => {
    allOpen.current = !everyOpen;
    writeAllOpen(!everyOpen);
    setOpen(everyOpen ? [] : seen);
  };

  return (
    <FoldsContext.Provider value={folds}>
      {seen.length > 1 && (
        <div className="-mt-2 mb-2 flex justify-end">
          <Button
            variant="ghost"
            size="sm"
            data-testid="folds-toggle-all"
            aria-pressed={everyOpen}
            onClick={toggleAll}
          >
            {everyOpen ? t("folds.closeAll") : t("folds.openAll")}
          </Button>
        </div>
      )}
      <AccordionPrimitive.Root
        data-slot="pane-folds"
        multiple
        hiddenUntilFound
        value={open}
        onValueChange={(next) => setOpen(next.map(String))}
        className={cn("flex flex-col gap-4", className)}
      >
        {children}
      </AccordionPrimitive.Root>
    </FoldsContext.Provider>
  );
}

/** A count beside a section's title. */
export function SectionBadge({ children }: { children: React.ReactNode }) {
  return <span className="numeric ml-2 text-ink">{children}</span>;
}

/** One fold: the section's title as the trigger, its groups as the panel. */
export function PaneFold({
  folds,
  title,
  hint,
  badge,
  closed,
  className,
  children,
  ...props
}: React.ComponentPropsWithoutRef<"section"> & {
  folds: Folds;
  title: string;
  hint?: React.ReactNode;
  badge?: React.ReactNode;
  closed?: boolean;
}) {
  const panel = React.useRef<HTMLDivElement>(null);
  React.useLayoutEffect(() => folds.register(title, closed), [folds, title, closed]);
  /* A fold the page opens as it draws is open at once, not grown open:
   * the height transition waits two frames past the first paint. */
  const [still, setStill] = React.useState(true);
  React.useEffect(() => {
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => setStill(false));
    });
    return () => cancelAnimationFrame(frame);
  }, []);
  /* A link to an id inside the fold (/settings/network#tor), and find in
   * page, which fires `beforematch` on a panel hidden until found. */
  React.useEffect(() => {
    const target = decodeURIComponent(location.hash.slice(1));
    if (target !== "" && panel.current?.querySelector(`[id="${CSS.escape(target)}"]`)) folds.reveal(title);
  }, [folds, title]);
  return (
    <AccordionPrimitive.Item
      value={title}
      render={<section {...props} />}
      data-fold={title}
      className={cn("flex flex-col has-[[role=listbox]:not([hidden])]:relative has-[[role=listbox]:not([hidden])]:z-10", className)}
    >
      <AccordionTrigger variant="heading" detail={hint}>
        {title}
        {badge !== undefined && <SectionBadge>{badge}</SectionBadge>}
      </AccordionTrigger>
      <AccordionContent ref={panel} data-still={still ? "" : undefined} className="pt-1.5 pb-0">
        {children}
      </AccordionContent>
    </AccordionPrimitive.Item>
  );
}
