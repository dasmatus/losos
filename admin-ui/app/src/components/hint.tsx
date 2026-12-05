import * as React from "react";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

/* A description that used to sit as grey helper text under a title. It now
 * lives in a hover/focus tooltip, and is named to the control with
 * aria-describedby (a visually hidden copy stays in the tree so a screen
 * reader still hears it when the popup is closed). The trigger is a tab
 * stop when `focusable` is set, so a keyboard can reach it.
 *
 *   <Hint text={t("profile.picture.detail")}>
 *     <p>{t("profile.picture.title")}</p>
 *   </Hint>
 */

export function Hint({
  text,
  children,
  side = "top",
  focusable = true,
  id: givenId,
  silent = false,
}: {
  text: React.ReactNode;
  children: React.ReactElement<{ "aria-describedby"?: string; tabIndex?: number; className?: string }>;
  side?: "top" | "bottom" | "left" | "right";
  focusable?: boolean;
  /** Use this id for the hidden description (and aria-describedby) so a
   *  parent control can point at it too. */
  id?: string;
  /** Tooltip only: the description already lives elsewhere (e.g. a
   *  FieldDescription the control points at with aria-describedby). */
  silent?: boolean;
}) {
  const autoId = React.useId();
  const id = givenId ?? autoId;
  const described = children.props["aria-describedby"];
  const joined = described === undefined || described === "" ? id : `${described} ${id}`;
  const host = typeof children.type === "string";
  const child = React.cloneElement(children, {
    "aria-describedby": silent ? described : joined,
    tabIndex: host && focusable ? (children.props.tabIndex ?? 0) : children.props.tabIndex,
    className: cn(
      children.props.className,
      host && "rounded-control outline-none",
      host && focusable && "focus-visible:ring-2 focus-visible:ring-accent/40",
    ),
  });
  return (
    <>
      {!silent && (
        <span id={id} data-slot="hint" className="sr-only">
          {text}
        </span>
      )}
      <TooltipProvider delay={200}>
        <Tooltip>
          {host ? (
            <TooltipTrigger render={child} />
          ) : (
            <TooltipTrigger
              render={
                <span
                  tabIndex={focusable ? 0 : undefined}
                  className={cn(
                    "inline-flex rounded-control outline-none",
                    focusable && "focus-visible:ring-2 focus-visible:ring-accent/40",
                  )}
                />
              }
            >
              {child}
            </TooltipTrigger>
          )}
          <TooltipContent side={side} className="max-w-[22rem] text-left">
            {text}
          </TooltipContent>
        </Tooltip>
      </TooltipProvider>
    </>
  );
}
