/* A small button beside a heading of LosOS Chat's list: as small as the
 * other headings' in the sidebar, bigger for a finger on a phone. */

import type * as React from "react";
import { Button } from "@/components/ui/button";
import { useSidebar } from "@/components/ui/sidebar";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { cn } from "@/lib/utils";

export function ListAction({ icon, label, className, ...props }: { icon: IconComponent; label: string } & Omit<React.ComponentProps<typeof Button>, "children" | "size" | "variant">) {
  const { isMobile } = useSidebar();
  return (
    <Button variant="ghost" size={isMobile ? "icon-sm" : "icon-xs"} className={cn(!isMobile && "rounded-[6px] text-faint hover:text-ink", className)} aria-label={label} title={label} {...props}>
      <KeylineIcon icon={icon} className={isMobile ? "size-4" : "size-3.5"} />
    </Button>
  );
}
