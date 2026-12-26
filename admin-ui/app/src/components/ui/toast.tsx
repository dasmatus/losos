import { toast as sonner } from "sonner";
import { Toaster as StatusStack } from "./sonner";
import { Confirmations } from "./toaster";
import { confirm, dismissAllConfirmations, type ToastButton } from "./use-toast";
import type { HandbookEntry } from "@/lib/handbook";
import { helpAction, type NotificationAction } from "@/lib/notification-actions";
import { recordNotification, type NotificationSource } from "@/lib/notification-center";

/* Status updates and confirmations, in the shape of a macOS notification.
 *
 * Two kinds, two components, one corner:
 *
 *   toast.status()  — something is happening or has to be waited for: the
 *                     box is rebuilding, is not ready for the password yet,
 *                     a payment is being finished in the other tab. Sonner
 *                     (sonner.tsx), shadcn's component for exactly this.
 *
 *   toast.success() — something is done: applied, grown, copied, unlocked,
 *   toast.error()     paid, or refused for good. shadcn's Toast (Radix,
 *   toast.done()      toaster.tsx), which the owner reads as the result.
 *
 * Both hang off the top-right corner and look the same; the confirmations
 * take the top and the status stack sits under them, never on them
 * (corner.ts). A confirmation that answers a status names it (`settles`),
 * and the status gives way the moment the result is there: "Applying your
 * changes" leaves as "Changes applied" arrives.
 *
 * Lifetimes are chosen here per kind rather than per call site, so an error
 * never leaves as fast as a success by somebody forgetting a number. A
 * status may be given an `id` and `duration: Infinity` to stay until it is
 * settled or dismissed.
 *
 * An error names its handbook page (`help`, lib/handbook.ts) and the toast
 * carries an icon that opens it; `index` when no page fits. Every
 * toast.error() call passes one, so no refusal leaves the owner with only
 * the box's sentence.
 *
 * The notification centre (lib/notification-center.ts) keeps every error, and
 * of the rest only what says `keep`: something somebody else did, a security
 * change, or the end of a job a person may have walked away from. A small
 * change of one's own ("Profile saved") is a toast and nothing more. With Do
 * not disturb on, what is kept goes to the bell and not to the corner; the
 * answer to a person's own click still shows, or it would be lost. */

export interface StatusOptions {
  /** A stable name, so a later status replaces it and a confirmation can settle it. */
  id?: string;
  /** How long it stays, in milliseconds; Infinity until settled or dismissed. */
  duration?: number;
  /** Whether the notification centre keeps it too. */
  keep?: boolean;
  /** Who the notification centre credits with this event; "system" by default. */
  source?: NotificationSource;
}

export interface ConfirmOptions {
  /** How long it stays, in milliseconds. Defaults per tone. */
  duration?: number;
  /** Whether the notification centre keeps it too; an error always is. */
  keep?: boolean;
  /** The id of the status this confirmation answers; it is dismissed first. */
  settles?: string;
  /** An icon on it and on its entry under the bell, for the one thing to do next. */
  action?: NotificationAction;
  /** A named button on the toast alone: the bell keeps links, not functions. */
  button?: ToastButton;
  /** Who the notification centre credits with this event; "system" by default. */
  source?: NotificationSource;
}

export interface ErrorOptions extends ConfirmOptions {
  /** The handbook page this error leads to; `index` for the chapter's start. */
  help: HandbookEntry;
}

export type ConfirmTone = "done" | "success" | "error";

/* Long enough to read a sentence, short enough that a run of three does not
 * pile up. An error gets longer: it is the one the owner may need to act on,
 * and it may carry the box's own words as a second line. */
export const STATUS_MS = 5000;
export const CONFIRM_MS: Record<ConfirmTone, number> = {
  done: 5000,
  success: 5000,
  error: 9000,
};

function status(title: string, description?: string, options: StatusOptions = {}): string | number {
  if (options.keep === true) {
    const recorded = recordNotification({ title, description, source: options.source, tone: "info" });
    if (recorded.queued) return `queued-${recorded.id}`;
  }
  return sonner.info(title, {
    ...(options.id !== undefined ? { id: options.id } : {}),
    duration: options.duration ?? STATUS_MS,
    ...(description !== undefined && description.length > 0 ? { description } : {}),
  });
}

function settle(
  tone: ConfirmTone,
  title: string,
  description?: string,
  options: ConfirmOptions & { help?: HandbookEntry } = {},
): string {
  const actions = [
    ...(options.action !== undefined ? [options.action] : []),
    ...(options.help !== undefined ? [helpAction(options.help)] : []),
  ];
  const recorded =
    tone === "error" || options.keep === true
      ? recordNotification({ title, description, actions, source: options.source, tone: tone === "error" ? "error" : "success" })
      : undefined;
  // An outcome still replaces the status that announced it, even when the
  // outcome itself is held back by Do not disturb.
  if (options.settles !== undefined) sonner.dismiss(options.settles);
  if (recorded?.queued === true) return `queued-${recorded.id}`;
  return confirm({
    tone,
    title,
    ...(description !== undefined && description.length > 0 ? { description } : {}),
    actions,
    ...(options.button !== undefined ? { button: options.button } : {}),
    duration: options.duration ?? CONFIRM_MS[tone],
  });
}

export const toast = {
  status,
  done: (title: string, description?: string, options?: ConfirmOptions) =>
    settle("done", title, description, options),
  success: (title: string, description?: string, options?: ConfirmOptions) =>
    settle("success", title, description, options),
  error: (title: string, description: string | undefined, options: ErrorOptions) =>
    settle("error", title, description, options),
  /** Dismiss a status by its id. */
  dismiss: (id: string | number) => sonner.dismiss(id),
  dismissAll: () => {
    sonner.dismiss();
    dismissAllConfirmations();
  },
};

/** Both stacks, mounted once per shell. */
export function Toaster() {
  return (
    <>
      <Confirmations />
      <StatusStack />
    </>
  );
}
