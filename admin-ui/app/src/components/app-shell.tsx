import * as React from "react";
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
 * the width, with no column ceiling, so a calendar, a canvas or a table of
 * files uses the window it was given. nix/tests/cloud-shell.nix measures the
 * logo and the sidebar on every one of these addresses on an installed box. */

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

/** An editor in `main`: the whole of it, framed like a card. */
export function ShellDocument({ children }: { children: React.ReactNode }) {
  return (
    <div data-shell-document="" className="min-h-0 flex-1 overflow-hidden rounded-card border border-line bg-surface">
      {children}
    </div>
  );
}
