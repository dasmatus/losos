import * as React from "react";

import { RowButton } from "@/components/ui/row-button";
import { useT } from "@/lib/i18n-react";
import { EditorView } from "@codemirror/view";
import { contextMenu } from "@/lib/context-menu";
import { cn } from "@/lib/utils";
import { renderNote, type Resolver } from "@/notes/markdown";
import { useNotesReady } from "@/notes/note-view";
import { layOut, replaceSlides, type Slide } from "./slides";
import "@/notes/note.css";
import "./markdown.css";

/* A slide as LosOS draws one: 16:9, the text in the middle of what is
 * left of it, centred, and every picture on the slide in a column on the
 * right. Sizes are in the slide's own width (container units), so the
 * same slide reads the same in the strip, beside the editor and on a
 * projector. */

export function SlideView({
  slide,
  resolver,
  className,
  current,
}: {
  slide: Slide;
  resolver: Resolver;
  className?: string;
  current?: boolean;
}) {
  const ready = useNotesReady();
  const laid = React.useMemo(() => layOut(ready ? renderNote(slide.source, resolver).html : ""), [ready, slide.source, resolver]);
  const pictures = laid.pictures.length > 0;
  return (
    <div className={cn("md-slide", className)} data-current={current ? "" : undefined}>
      <div className="md-slide-inner" data-pictures={pictures ? "" : undefined}>
        {/* Sanitised by renderNote (DOMPurify, no style), then only split. */}
        <div className="md-slide-text note-body" dangerouslySetInnerHTML={{ __html: laid.text }} />
        {pictures && <div className="md-slide-pictures" dangerouslySetInnerHTML={{ __html: laid.pictures.join("") }} />}
      </div>
    </div>
  );
}

/** Every slide small, the one being edited marked; a click goes to it.
 * The list is the scroll view: only as tall as the column, the rest of
 * the slides moving inside it. */
export function Filmstrip({
  slides,
  current,
  resolver,
  onPick,
  onPresent,
  view,
}: {
  slides: readonly Slide[];
  current: number;
  resolver: Resolver;
  onPick: (index: number) => void;
  /** `F` in the strip starts presenting, as in the paper editor. */
  onPresent?: () => void;
  view?: EditorView | null;
}) {
  const t = useT();
  const ref = React.useRef<HTMLOListElement>(null);
  React.useEffect(() => {
    ref.current?.querySelector<HTMLElement>(`[data-index="${current}"]`)?.scrollIntoView({ block: "nearest" });
  }, [current]);

  const applySlides = React.useCallback(
    (next: Slide[]) => {
      if (view === null || view === undefined) return;
      replaceSlides(view, next);
    },
    [view],
  );

  const menu = contextMenu((hit) => {
    const el = (hit.target as Element).closest("[data-slide-index]");
    const i = el === null ? current : Number(el.getAttribute("data-slide-index"));
    const n = slides.length;
    return {
      label: t("paper.slides"),
      sections: [
        [
          {
            id: "slide-new",
            label: t("office.tool.newSlide"),
            keys: ["Ctrl M"],
            onSelect: () => {
              const next = [...slides];
              next.splice(i + 1, 0, { source: "\n## New slide\n", line: 0 });
              applySlides(next);
            },
          },
          {
            id: "slide-delete",
            label: t("paper.slide.delete"),
            keys: ["Ctrl Shift Backspace"],
            danger: true,
            hidden: n <= 1,
            onSelect: () => {
              if (n <= 1) return;
              const next = [...slides];
              next.splice(i, 1);
              applySlides(next);
            },
          },
        ],
        [
          {
            id: "slide-up",
            label: t("paper.slide.moveUp"),
            keys: ["Ctrl Shift Up"],
            hidden: i === 0,
            onSelect: () => {
              if (i === 0) return;
              const next = [...slides];
              [next[i - 1]!, next[i]!] = [next[i]!, next[i - 1]!];
              applySlides(next);
            },
          },
          {
            id: "slide-down",
            label: t("paper.slide.moveDown"),
            keys: ["Ctrl Shift Down"],
            hidden: i === n - 1,
            onSelect: () => {
              if (i === n - 1) return;
              const next = [...slides];
              [next[i]!, next[i + 1]!] = [next[i + 1]!, next[i]!];
              applySlides(next);
            },
          },
        ],
      ],
    };
  });

  React.useEffect(() => {
    const el = ref.current;
    if (el === null) return;
    return menu(el);
  }, [menu]);

  return (
    <ol
      ref={ref}
      className="md-strip flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3"
      aria-label={t("office.md.slides")}
      data-testid="md-strip"
      onKeyDown={(e) => {
        if ((e.key === "f" || e.key === "F") && onPresent !== undefined) {
          e.preventDefault();
          onPresent();
        }
      }}
    >
      {slides.map((slide, i) => (
        <li key={i} data-slide-index={i} data-index={i} >
          <RowButton
            current={i === current}
            className="items-start p-1"
            aria-label={t("office.md.goToSlide", { n: i + 1 })}
            aria-current={i === current ? "true" : undefined}
            onClick={() => onPick(i)}
          >
            <span className="w-4 shrink-0 pt-0.5 text-right text-[11px] text-ink tabular-nums">{i + 1}</span>
            <SlideView slide={slide} resolver={resolver} className="pointer-events-none min-w-0 flex-1" />
          </RowButton>
        </li>
      ))}
    </ol>
  );
}
