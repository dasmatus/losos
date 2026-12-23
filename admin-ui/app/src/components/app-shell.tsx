import * as React from "react";
import { AppWindowSlot, AppWindowSpace } from "@/components/app-slots";
import { ShellPixelField } from "@/components/pixel-field/shell-field";
import { SidebarProvider } from "@/components/ui/sidebar";
import { cn } from "@/lib/utils";

/* The frame every screen of the box sits in: the admin pages at /, LosOS
 * Cloud at /cloud/ and the Office editor in both. The same sidebar
 * (components/app-sidebar.tsx) at the same width on every address, so going
 * from one app to the next, or opening a document, moves nothing but the
 * page itself.
 *
 * There is no bar across the top any more. The sidebar runs the whole
 * height of the window, flush with its left edge, and holds what the bar
 * held: the box's name and logo at its head, the palette in a field under
 * them, and the person's menu at its foot, where sidebar-10 puts it. What
 * the bar and its margins took is the page's now: `main` has the rest of
 * the width, with no column ceiling, so a calendar or a canvas uses the
 * window it was given; a page of lists keeps to a PageColumn in its middle. nix/tests/cloud-shell.nix measures the
 * logo and the sidebar on every one of these addresses on an installed box. */

/** The outside of the frame: the page's ground and the person's background
 *  behind everything in it. `signedOut` shows the sign-in's own field. */
export function ShellFrame({
  signedOut = false,
  className,
  children,
  ...props
}: React.ComponentProps<"div"> & { signedOut?: boolean }) {
  return (
    <div className={cn("losos-shell min-h-dvh text-ink", className)} {...props}>
      <ShellPixelField signedOut={signedOut} />
      {!signedOut && <AppWindowSlot />}
      {!signedOut && <AppWindowSpace strip />}
      {children}
    </div>
  );
}

/** The sidebar and `main` side by side, full bleed. `fill` gives `main` the
 *  rest of the window's height and no document scroll, for an editor. */
export function ShellBody({
  sidebar,
  fill = false,
  className,
  children,
}: {
  sidebar: React.ReactNode;
  fill?: boolean;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <SidebarProvider
      data-shell-body=""
      className={cn("flex w-full", fill ? "min-h-0 flex-1 overflow-hidden" : "min-h-dvh", className)}
    >
      {sidebar}
      <main
        className={cn(
          "min-w-0 flex-1",
          fill ? "flex min-h-0 flex-col p-3 sm:p-4" : "px-4 py-5 pb-12 sm:px-6",
        )}
      >
        {children}
      </main>
    </SidebarProvider>
  );
}

/** The column a page of lists keeps to in the middle of `main`, as LosOS
 *  Repos and every place in LosOS Cloud do. `wide` is for a list and what is
 *  open in it side by side. */
export function PageColumn({ wide = false, children }: { wide?: boolean; children: React.ReactNode }) {
  return (
    <div data-page-column="" className={cn("mx-auto w-full px-4 pt-5 pb-12 sm:px-6", wide ? "max-w-[100rem]" : "max-w-6xl")}>
      {children}
    </div>
  );
}

/** An editor in `main`: the whole of it, framed like a card. */
export function ShellDocument({ children }: { children: React.ReactNode }) {
  return (
    <div data-shell-document="" className="min-h-0 flex-1 overflow-hidden rounded-card border border-line bg-surface">
      {children}
    </div>
  );
}
