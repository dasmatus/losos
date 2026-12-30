import * as React from "react";
import { type TipHandlers, useHintTip } from "@/components/hint-tip";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { CircleQuestion } from "@keyline-icons/react";

/* The one way to explain something in the LosOS pages. There is no grey
 * helper text: an explanation is a tooltip on the thing it explains, opened
 * at the pointer (the cursor turns into the coho salmon while it is open),
 * by a tap on a touch screen, or under the trigger on keyboard focus. A
 * visually hidden copy stays in the tree and is named to the trigger with
 * aria-describedby, so a screen reader hears it whether or not the popup is
 * open. `nix/check-gray.ts` refuses new grey words.
 *
 *   <Hint text={t("profile.picture.detail")}>
 *     <p>{t("profile.picture.title")}</p>
 *   </Hint>
 */

type HintChild = React.ReactElement<
  Partial<TipHandlers> & {
    "aria-describedby"?: string;
    "data-hint-open"?: string;
    tabIndex?: number;
    className?: string;
  }
>;

/** Runs the child's own handler first, then the hint's. */
function joinHandlers(own: Partial<TipHandlers>, tip: TipHandlers): TipHandlers {
  const joined = { ...tip };
  for (const name of Object.keys(tip) as Array<keyof TipHandlers>) {
    const first = own[name] as ((event: never) => void) | undefined;
    const second = tip[name] as (event: never) => void;
    if (first !== undefined) {
      (joined[name] as (event: never) => void) = (event: never) => {
        first(event);
        second(event);
      };
    }
  }
  return joined;
}

/** What a parent can do with a hint it does not render the trigger of. */
export interface HintControl {
  showUnder: (element: HTMLElement) => void;
  close: () => void;
}

export function Hint({
  text,
  children,
  focusable = true,
  id: givenId,
  silent = false,
  forward = false,
  control,
}: {
  text: React.ReactNode;
  children: HintChild;
  /** Kept for callers written against the Base UI tooltip; the popup now
   *  goes where the pointer is. */
  side?: "top" | "bottom" | "left" | "right";
  focusable?: boolean;
  /** Use this id for the hidden description (and aria-describedby) so a
   *  parent control can point at it too. */
  id?: string;
  /** Tooltip only: the description already lives elsewhere (e.g. a
   *  FieldDescription the control points at with aria-describedby). */
  silent?: boolean;
  /** The child is a component that spreads its props onto its own element
   *  (Label, ItemTitle), so the hint can sit on it without a wrapper. */
  forward?: boolean;
  /** Lets a parent open this hint under a control that has focus. */
  control?: React.Ref<HintControl>;
}) {
  const autoId = React.useId();
  const id = givenId ?? autoId;
  const { open, handlers, render, showUnder, close } = useHintTip();
  React.useImperativeHandle(control, () => ({ showUnder, close }), [showUnder, close]);
  const described = children.props["aria-describedby"];
  const joined = described === undefined || described === "" ? id : `${described} ${id}`;
  const host = forward || typeof children.type === "string";
  const ring = "rounded-control outline-none focus-visible:ring-2 focus-visible:ring-accent/40";
  const cursor = open === "pointer" ? "" : undefined;
  const trigger = host
    ? React.cloneElement(children, {
        ...joinHandlers(children.props, handlers),
        "aria-describedby": silent ? described : joined,
        "data-hint-open": cursor,
        ...(focusable && children.props.tabIndex === undefined ? { tabIndex: 0 } : {}),
        className: cn(children.props.className, focusable ? ring : "rounded-control outline-none"),
      })
    : (
        <span
          {...handlers}
          data-slot="hint-trigger"
          data-hint-open={cursor}
          aria-describedby={silent ? undefined : id}
          tabIndex={focusable ? 0 : undefined}
          className={cn("inline-flex", ring)}
        >
          {children}
        </span>
      );
  return (
    <>
      {!silent && (
        <span id={id} data-slot="hint" className="sr-only">
          {text}
        </span>
      )}
      {trigger}
      {render(text)}
    </>
  );
}

/** A name with its detail in a hint, or alone while there is no detail. */
export function Explained({ text, focusable, children }: { text: string | null | undefined; focusable?: boolean; children: HintChild }) {
  if (text === null || text === undefined || text === "") return children;
  return (
    <Hint text={text} focusable={focusable}>
      {children}
    </Hint>
  );
}

/** A hint with nothing else to hang on: a small mark in the accent colour
 *  whose tooltip is the explanation. Prefer a Hint on the title it
 *  explains; use this where there is no title, such as beside a sentence. */
export function HintMark({ text, id, className }: { text: React.ReactNode; id?: string; className?: string }) {
  const t = useT();
  return (
    <Hint text={text} id={id}>
      <span
        role="img"
        aria-label={t("ui.hint.more")}
        data-slot="hint-mark"
        className={cn("inline-flex size-4 shrink-0 items-center justify-center align-middle text-accent", className)}
      >
        <KeylineIcon icon={CircleQuestion} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </span>
    </Hint>
  );
}
