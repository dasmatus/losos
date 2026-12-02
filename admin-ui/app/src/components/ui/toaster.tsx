import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { useT } from "@/lib/i18n-react";
import { Button } from "./button";
import { reportConfirmationsHeight } from "./corner";
import { HelpLink } from "./help-link";
import {
  Toast,
  ToastClose,
  ToastDescription,
  ToastProvider,
  ToastTitle,
  ToastViewport,
} from "./toast-primitives";
import { type ConfirmationTone, dismissConfirmation, useConfirmations } from "./use-toast";
import { Alert, CircleCheck, Info } from "@keyline-icons/react";

/* shadcn's Toaster: renders the confirmation store (use-toast.ts) through
 * the Toast primitives, newest at the top of the top-right corner. One per
 * shell, mounted by the house <Toaster/> in toast.tsx next to the status
 * stack, whose offset follows this list's height (corner.ts). */

const ICONS: Record<ConfirmationTone, typeof CircleCheck> = {
  done: Info,
  success: CircleCheck,
  error: Alert,
};

/** `className` moves the corner, as Diagrams does to clear its toolbar. */
export function Confirmations({ className }: { className?: string } = {}) {
  const items = useConfirmations();
  const t = useT();
  const viewport = React.useRef<HTMLOListElement>(null);

  React.useEffect(() => {
    const list = viewport.current;
    if (list === null) return;
    const observer = new ResizeObserver(() => {
      reportConfirmationsHeight(list.getBoundingClientRect().height);
    });
    observer.observe(list);
    return () => {
      observer.disconnect();
      reportConfirmationsHeight(0);
    };
  }, []);

  return (
    <ToastProvider swipeDirection="right" label={t("ui.confirmations")}>
      {items.map((item) => (
        <Toast
          key={item.id}
          tone={item.tone}
          open={item.open}
          duration={item.duration}
          onOpenChange={(open) => {
            if (!open) dismissConfirmation(item.id);
          }}
          data-toast=""
          data-tone={item.tone}
        >
          <span aria-hidden="true" className="mt-px shrink-0 text-[var(--tone)]">
            <KeylineIcon icon={ICONS[item.tone]} size={20} strokeWidth={1.5} color="currentColor" />
          </span>
          <div className="min-w-0 flex-1 py-px">
            <ToastTitle>{item.title}</ToastTitle>
            {item.description !== undefined && item.description.length > 0 ? (
              <ToastDescription>{item.description}</ToastDescription>
            ) : null}
            {item.help !== undefined ? <HelpLink entry={item.help} className="mt-1.5" /> : null}
            {item.action !== undefined ? (
              <Button
                size="xs"
                variant="secondary"
                className="mt-2"
                onClick={() => {
                  item.action?.onClick();
                  dismissConfirmation(item.id);
                }}
              >
                {item.action.label}
              </Button>
            ) : null}
          </div>
          <ToastClose aria-label={t("ui.dismiss")} />
        </Toast>
      ))}
      <ToastViewport ref={viewport} label={t("ui.confirmations")} className={className} />
    </ToastProvider>
  );
}
