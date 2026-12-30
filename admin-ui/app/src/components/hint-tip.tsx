import * as React from "react";
import { createPortal } from "react-dom";

/* The moving part of a hint (components/hint.tsx): a tooltip that opens at
 * the pointer and follows it, at the touch point on a tap, and under the
 * trigger when the keyboard focuses it. It is a `popover` so it shows in the
 * top layer, above a modal <dialog> too, and every position is a CSSOM
 * write, which the admin CSP allows (no inline style attribute, no
 * <style>). It takes no pointer events, so it never steals the hover that
 * keeps it open. */

enum Tip {
  /** Milliseconds the pointer rests before the hint opens. */
  Delay = 160,
  /** Distance from the hotspot to the popup, past the salmon cursor. */
  PastCursorX = 18,
  PastCursorY = 26,
  /** Gap kept from the trigger and from the window's edges. */
  Gap = 8,
}

/** Whether the Tab key brought the focus. A text field matches
 *  :focus-visible after a click and when a dialog opens on it too, and a
 *  hint opened then covers the dialog's own buttons. The handbook renders
 *  this file with no document too. */
export class TabFocus {
  private static last = false;

  static {
    if (typeof document !== "undefined") TabFocus.watch();
  }

  private static watch(): void {
    document.addEventListener("keydown", (event) => { TabFocus.last = event.key === "Tab"; }, true);
    document.addEventListener("pointerdown", () => { TabFocus.last = false; }, true);
  }

  static brought(): boolean {
    return TabFocus.last;
  }
}

export type TipSource = "pointer" | "touch" | "focus";

interface Spot {
  x: number;
  y: number;
  from: TipSource;
}

export interface TipHandlers {
  onPointerEnter: (event: React.PointerEvent<HTMLElement>) => void;
  onPointerMove: (event: React.PointerEvent<HTMLElement>) => void;
  onPointerLeave: (event: React.PointerEvent<HTMLElement>) => void;
  onPointerDown: (event: React.PointerEvent<HTMLElement>) => void;
  onFocus: (event: React.FocusEvent<HTMLElement>) => void;
  onBlur: (event: React.FocusEvent<HTMLElement>) => void;
  onKeyDown: (event: React.KeyboardEvent<HTMLElement>) => void;
}

/** Puts the popup next to the spot, flipped to the other side of it where
 *  the window would cut it off. */
function place(popup: HTMLElement, spot: Spot) {
  const width = popup.offsetWidth;
  const height = popup.offsetHeight;
  const pastX = spot.from === "focus" ? 0 : Tip.PastCursorX;
  const pastY = spot.from === "focus" ? Tip.Gap : Tip.PastCursorY;
  let left = spot.x + pastX;
  let top = spot.y + pastY;
  if (left + width > window.innerWidth - Tip.Gap) left = Math.max(Tip.Gap, window.innerWidth - width - Tip.Gap);
  if (top + height > window.innerHeight - Tip.Gap) top = Math.max(Tip.Gap, spot.y - height - Tip.Gap);
  popup.style.left = `${left}px`;
  popup.style.top = `${top}px`;
}

/** State and event handlers for one hint. `open` names how it was opened,
 *  so the caller can show the salmon cursor for the pointer only. */
export function useHintTip() {
  const [open, setOpen] = React.useState<TipSource | null>(null);
  const spot = React.useRef<Spot>({ x: 0, y: 0, from: "pointer" });
  const popup = React.useRef<HTMLDivElement | null>(null);
  const timer = React.useRef<number | undefined>(undefined);
  const trigger = React.useRef<HTMLElement | null>(null);

  const close = React.useCallback(() => {
    window.clearTimeout(timer.current);
    setOpen(null);
  }, []);

  React.useLayoutEffect(() => {
    const node = popup.current;
    if (open === null || node === null) return;
    if (!node.matches(":popover-open")) node.showPopover();
    place(node, spot.current);
  }, [open]);

  React.useEffect(() => {
    if (open === null) return;
    const outside = (event: PointerEvent) => {
      if (!(event.target instanceof Node) || trigger.current?.contains(event.target) !== true) close();
    };
    document.addEventListener("pointerdown", outside, true);
    window.addEventListener("scroll", close, true);
    window.addEventListener("blur", close);
    return () => {
      document.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("blur", close);
    };
  }, [open, close]);

  React.useEffect(() => () => window.clearTimeout(timer.current), []);

  /** Opens the hint under another element that took keyboard focus, such
   *  as the input a field label describes. */
  const showUnder = React.useCallback((element: HTMLElement) => {
    trigger.current = element;
    const box = element.getBoundingClientRect();
    spot.current = { x: box.left, y: box.bottom, from: "focus" };
    setOpen("focus");
  }, []);

  const handlers: TipHandlers = {
    onPointerEnter: (event) => {
      if (event.pointerType === "touch") return;
      trigger.current = event.currentTarget;
      spot.current = { x: event.clientX, y: event.clientY, from: "pointer" };
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => setOpen("pointer"), Tip.Delay);
    },
    onPointerMove: (event) => {
      if (event.pointerType === "touch") return;
      spot.current = { x: event.clientX, y: event.clientY, from: "pointer" };
      if (popup.current !== null && open === "pointer") place(popup.current, spot.current);
    },
    onPointerLeave: (event) => {
      if (event.pointerType !== "touch") close();
    },
    onPointerDown: (event) => {
      if (event.pointerType !== "touch") return;
      trigger.current = event.currentTarget;
      spot.current = { x: event.clientX, y: event.clientY, from: "touch" };
      setOpen((was) => (was === "touch" ? null : "touch"));
    },
    onFocus: (event) => {
      if (event.currentTarget.matches(":focus-visible")) showUnder(event.currentTarget);
    },
    onBlur: () => close(),
    onKeyDown: (event) => {
      if (event.key === "Escape" && open !== null) {
        event.stopPropagation();
        close();
      }
    },
  };

  const render = (text: React.ReactNode) =>
    open === null
      ? null
      : createPortal(
          <div
            ref={popup}
            popover="manual"
            aria-hidden="true"
            data-slot="hint-popup"
            data-source={open}
            className="pointer-events-none fixed inset-auto m-0 max-w-[22rem] animate-fade-in overflow-visible rounded-control border-0 bg-ink px-2.5 py-1.5 text-left text-[12.5px] leading-snug wrap-anywhere text-surface shadow-md motion-reduce:animate-none"
          >
            {text}
          </div>,
          document.body,
        );

  return { open, handlers, render, showUnder, close };
}
