import { StatusDot } from "@/components/ui/badge";
import { healthDot, healthWord, useBoxHealth, useBoxName } from "@/lib/box-status";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

/* The box's name and whether it is answering: the same pair Overview draws
 * (screens/Home.tsx), from the same poller (lib/box-status.ts). */

export function useBoxStatusLine(): { name: string; health: ReturnType<typeof useBoxHealth>; word: string } {
  const t = useT();
  const name = useBoxName();
  const health = useBoxHealth();
  return { name, health, word: t(healthWord(health)) };
}

/** Name on the first line, green (or not) dot and "Answering" on the second. */
export function BoxStatus({ className }: { className?: string }) {
  const { name, health, word } = useBoxStatusLine();
  return (
    <div className={cn("min-w-0", className)} data-testid="sidebar-box-status" data-health={health}>
      <p className="truncate text-[13px] leading-tight font-semibold text-ink" data-testid="sidebar-box-name">
        {name}
      </p>
      <p className="mt-0.5 flex min-w-0 items-center gap-1.5 truncate text-[11.5px] leading-tight text-muted">
        <StatusDot state={healthDot(health)} />
        <span data-testid="sidebar-box-health">{word}</span>
      </p>
    </div>
  );
}

/** One line for a compact-rail tooltip: "mattbox · Answering". */
export function boxStatusTip(name: string, word: string): string {
  return `${name} · ${word}`;
}
