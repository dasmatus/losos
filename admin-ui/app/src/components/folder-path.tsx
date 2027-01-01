import * as React from "react";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { ArrowLeft, ArrowRight } from "@keyline-icons/react";

/* Where a file dialog stands: the top, each folder on the way, and a button
 * that goes up one. Every picker of Cloud files draws this one, so a path
 * reads the same whether a file is pinned, moved, attached or opened.
 * Paths have no slash in front; the top is "". */
export function FolderPath({
  label,
  home,
  up,
  path,
  onOpen,
}: {
  /** What the row is, for a screen reader. */
  label: string;
  /** The top's name. */
  home: string;
  /** What the button up says. */
  up: string;
  path: string;
  onOpen: (path: string) => void;
}) {
  const parts = path.split("/").filter((part) => part !== "");
  const folders = [{ name: home, to: "" }, ...parts.map((name, i) => ({ name, to: parts.slice(0, i + 1).join("/") }))];
  return (
    <nav aria-label={label} data-slot="folder-path" className="flex min-w-0 flex-wrap items-center gap-1 text-[13px]">
      {parts.length > 0 && (
        <Button size="icon-xs" variant="ghost" aria-label={up} onClick={() => onOpen(parts.slice(0, -1).join("/"))}>
          <KeylineIcon icon={ArrowLeft} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      )}
      {folders.map(({ name, to }, i) => {
        const last = i === folders.length - 1;
        return (
          <React.Fragment key={to}>
            {i > 0 && <KeylineIcon icon={ArrowRight} size={12} strokeWidth={1.5} color="currentColor" className="shrink-0 text-faint" aria-hidden="true" />}
            <Button
              size="inline"
              variant="ghost"
              className={cn("max-w-40 px-1", last && "font-medium text-ink")}
              aria-current={last ? "location" : undefined}
              onClick={() => onOpen(to)}
            >
              <span className="truncate">{name}</span>
            </Button>
          </React.Fragment>
        );
      })}
    </nav>
  );
}
