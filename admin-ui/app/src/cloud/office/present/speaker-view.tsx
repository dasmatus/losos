/* What the speaker sees: this slide and the next, the notes, the time and
 * the way between slides. Over the slides of a single screen (`over`) it
 * leaves this slide out, which is behind it. */

import { ArrowLeft, ArrowRight, X } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import type { Moves } from "./keys";
import type { Deck } from "./show";

export function SpeakerView({
  deck,
  at,
  clock,
  moves,
  over,
  waiting,
}: {
  deck: Deck;
  at: number;
  clock: string;
  moves: Moves;
  over: boolean;
  /** The slides' window is not on a screen of its own yet. */
  waiting: boolean;
}) {
  const t = useT();
  const last = at >= deck.count - 1;
  const step = (label: string, icon: typeof X, run: () => void, disabled = false) => (
    <Button variant="ghost" size="icon" aria-label={label} onClick={run} disabled={disabled} data-present-button="">
      <KeylineIcon icon={icon} size={20} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );
  return (
    <section className="present-speaker" data-over={over ? "" : undefined} aria-label={t("present.speakerWindow")} data-testid="present-speaker">
      <header className="present-bar">
        <span className="present-clock" role="timer" aria-label={t("paper.present.timer")} data-testid="present-clock">
          {clock}
        </span>
        <span className="present-steps">
          {step(t("office.md.previous"), ArrowLeft, () => moves.by(-1), at === 0)}
          <span className="present-count" data-testid="present-count">
            {at + 1} / {deck.count}
          </span>
          {step(t("office.md.next"), ArrowRight, () => moves.by(1), last)}
          {step(t("office.md.stopPresenting"), X, moves.end)}
        </span>
      </header>
      {waiting && (
        <p className="present-waiting" role="status" data-testid="present-waiting">
          {t("present.moveWindow")}
        </p>
      )}
      <div className="present-panes">
        {!over && <div className="present-pane present-now">{deck.slide(at, false)}</div>}
        <div className="present-side">
          <h2>{last ? t("paper.present.last") : t("paper.present.next")}</h2>
          {!last && (
            <div className="present-pane" data-testid="present-next">
              {deck.slide(at + 1, false)}
            </div>
          )}
          <h2>{t("present.notes")}</h2>
          <div className="present-notes" data-testid="present-notes">
            {deck.notes(at) ?? t("present.noNotes")}
          </div>
        </div>
      </div>
    </section>
  );
}
