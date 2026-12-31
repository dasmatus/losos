/* A `.slides` presentation, presented (../present/). */

import * as React from "react";
import { Show, type Deck } from "../present/show";
import type { SlideShown } from "./present";
import { SlideFace } from "./slide-face";

/** The speaker notes inside a slide's drawn HTML, already allowlisted. */
function notesOf(html: string): string {
  const doc = new DOMParser().parseFromString(html, "text/html");
  return [...doc.querySelectorAll(".mdx-speaker-notes")].map((n) => n.innerHTML).join("");
}

export function Presenter({ slides, start, onClose }: { slides: SlideShown[]; start: number; onClose: (at: number) => void }) {
  const deck = React.useMemo<Deck>(
    () => ({
      count: slides.length,
      slide: (i, live) => (
        <div className="present-face">{slides[i] !== undefined && <SlideFace key={live ? i : undefined} slide={slides[i]} moving={live} />}</div>
      ),
      notes: (i) => {
        const html = notesOf(slides[i]?.html ?? "");
        return html === "" ? null : <div className="mdx-document" dangerouslySetInnerHTML={{ __html: html }} />;
      },
    }),
    [slides],
  );
  return <Show deck={deck} start={start} onClose={onClose} testId="paper-presenter" />;
}
