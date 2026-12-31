/* A Markdown presentation, presented (../present/). Markdown has no
 * speaker notes, so the speaker's view says there are none. */

import * as React from "react";
import type { Resolver } from "@/notes/markdown";
import { Show, type Deck } from "../present/show";
import { SlideView } from "./slide";
import type { Slide } from "./slides";

export function Presenter({
  slides,
  start,
  resolver,
  onClose,
}: {
  slides: readonly Slide[];
  start: number;
  resolver: Resolver;
  onClose: (at: number) => void;
}) {
  const deck = React.useMemo<Deck>(
    () => ({
      count: slides.length,
      slide: (i) => <div className="present-face">{slides[i] !== undefined && <SlideView slide={slides[i]} resolver={resolver} />}</div>,
      notes: () => null,
    }),
    [slides, resolver],
  );
  return <Show deck={deck} start={start} onClose={onClose} testId="md-presenter" />;
}
