import type * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { X } from "@keyline-icons/react";

export interface CallPanelProps extends Omit<React.ComponentPropsWithoutRef<"section">, "title"> {
  title: string;
  /** The panel's explanation, as the title's hint. */
  hint?: React.ReactNode;
  /** A line under the title that changes while the panel is open. */
  status?: React.ReactNode;
  onClose: () => void;
}

/* A panel over a call: its title, a way to close it, and its controls. The
 * call goes on behind it, so it is not a modal Dialog. */
export function CallPanel({ title, hint, status, onClose, className, children, ...props }: CallPanelProps) {
  const t = useT();
  const heading = <h3 className="font-medium text-ink">{title}</h3>;
  return (
    <section
      role="dialog"
      aria-label={title}
      className={cn(
        "absolute inset-x-3 top-16 z-10 mx-auto flex max-w-xl flex-col gap-4 rounded-card border border-line bg-surface p-4 shadow-pop sm:inset-x-6",
        className,
      )}
      {...props}
    >
      <header className="flex items-start justify-between gap-3">
        <div>
          {hint === undefined ? heading : <Hint text={hint}>{heading}</Hint>}
          {status}
        </div>
        <Button variant="ghost" size="icon-sm" aria-label={t("calls.close")} onClick={onClose}>
          <KeylineIcon icon={X} size={16} />
        </Button>
      </header>
      {children}
    </section>
  );
}
