/* A presentation while it is given: the slides, and nothing else, for the
 * people watching; the speaker's view on the other screen when there is
 * one (use-windows.ts), or over the slide while N holds it open. */

import * as React from "react";
import { createPortal } from "react-dom";
import { useT } from "@/lib/i18n-react";
import { listen, type Moves } from "./keys";
import { SpeakerView } from "./speaker-view";
import { useClock } from "./use-clock";
import { useWindows } from "./use-windows";
import "./present.css";

/** What a kind of presentation gives to be shown. */
export interface Deck {
  count: number;
  /** One slide; `live` for the one people watch. */
  slide: (index: number, live: boolean) => React.ReactNode;
  /** The speaker's notes to a slide, or null when it has none. */
  notes: (index: number) => React.ReactNode;
}

/** Shows `deck` from `start`; `onClose` gets the slide it ended on. */
export function Show({ deck, start, onClose, testId }: { deck: Deck; start: number; onClose: (at: number) => void; testId: string }) {
  const t = useT();
  const [at, setAt] = React.useState(start);
  const [open, setOpen] = React.useState(false);
  const clock = useClock();
  const stage = React.useRef<HTMLDivElement>(null);
  const last = deck.count - 1;
  const end = () => onClose(at);
  const titles = { speaker: t("present.speakerWindow"), slides: t("present.slidesWindow") };
  const { layout, side, filled, split, fill } = useWindows(stage, titles, end);

  const moves: Moves = {
    by: (slides) => setAt((n) => Math.max(0, Math.min(last, n + slides))),
    first: () => setAt(0),
    last: () => setAt(last),
    notes: () => setOpen((v) => !v),
    split,
    end,
  };
  const latest = React.useRef(moves);
  latest.current = moves;
  React.useEffect(() => {
    stage.current?.focus();
    return listen(window, () => latest.current);
  }, []);
  React.useEffect(() => (side === null ? undefined : listen(side, () => latest.current)), [side]);

  const waiting = layout !== "alone" && !filled;
  const onPress = (e: React.MouseEvent) => {
    if (waiting) return fill();
    const width = (e.view as unknown as Window).innerWidth;
    moves.by(e.clientX > width / 3 ? 1 : -1);
  };
  const slides = (
    <div className="present-stage" data-testid="present-stage" onClick={onPress}>
      {deck.slide(at, true)}
    </div>
  );
  const speaker = (over: boolean) => (
    <SpeakerView deck={deck} at={at} clock={clock} moves={moves} over={over} waiting={waiting} />
  );

  return createPortal(
    <div
      ref={stage}
      tabIndex={-1}
      role="dialog"
      aria-modal="true"
      aria-label={t("office.md.presenting", { n: at + 1, of: deck.count })}
      data-testid={testId}
      data-layout={layout}
      className="present-root"
    >
      {layout === "carried" ? speaker(false) : slides}
      {layout === "alone" && open && speaker(true)}
      {side !== null && createPortal(<div className="present-root">{layout === "carried" ? slides : speaker(false)}</div>, side.document.body)}
    </div>,
    document.body,
  );
}
