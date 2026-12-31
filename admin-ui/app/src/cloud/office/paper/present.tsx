/* A presentation's slides as they are shown: drawn by losos-mdx from each
 * `<Slide>`'s own text, so the strip, the full screen and an export show
 * the same thing. The HTML has been through the crate's allowlist; the
 * speaker notes are in it, and only the speaker sees them (presenter.tsx). */

import * as React from "react";
import type { Node as PMNode } from "prosemirror-model";
import { RowButton } from "@/components/ui/row-button";
import { contextMenu } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { block } from "@/mdx/to-mdx";
import { renderMdx, type Resolver } from "@/mdx/wasm";
import { SlideFace } from "./slide-face";

export interface SlideShown {
  /** Where the slide starts in the page, for going to it. */
  pos: number;
  layout: string;
  html: string;
  title: string;
}

/** The slides of `doc`, drawn. Blocks outside any slide are left out. */
export function slidesOf(doc: PMNode, resolver: Resolver): SlideShown[] {
  const out: SlideShown[] = [];
  doc.forEach((node, offset) => {
    if (node.type.name !== "slide") return;
    let html = "";
    try {
      html = renderMdx(block(node), "mdx", resolver).html;
    } catch {
      html = "";
    }
    let title = "";
    node.descendants((n) => {
      if (title === "" && n.type.name === "heading") title = n.textContent;
      return title === "";
    });
    out.push({ pos: offset, layout: String(node.attrs["layout"]), html, title });
  });
  return out;
}

export type SlideCommand = "new" | "duplicate" | "delete" | "up" | "down";

export function Filmstrip({
  slides,
  current,
  onPick,
  onCommand,
  onPresent,
}: {
  slides: SlideShown[];
  current: number;
  onPick: (index: number) => void;
  onCommand: (index: number, command: SlideCommand) => void;
  onPresent?: () => void;
}) {
  const t = useT();
  const ref = React.useRef<HTMLElement>(null);
  const menu = contextMenu((hit) => {
    const el = (hit.target as Element).closest("[data-slide-index]");
    const i = el === null ? current : Number(el.getAttribute("data-slide-index"));
    return {
      label: t("paper.slides"),
      sections: [
        [
          { id: "slide-new", label: t("office.tool.newSlide"), onSelect: () => onCommand(i, "new") },
          { id: "slide-duplicate", label: t("paper.slide.duplicate"), onSelect: () => onCommand(i, "duplicate") },
          { id: "slide-delete", label: t("paper.slide.delete"), danger: true, hidden: slides.length <= 1, onSelect: () => onCommand(i, "delete") },
        ],
        [
          { id: "slide-up", label: t("paper.slide.moveUp"), hidden: i === 0, onSelect: () => onCommand(i, "up") },
          { id: "slide-down", label: t("paper.slide.moveDown"), hidden: i === slides.length - 1, onSelect: () => onCommand(i, "down") },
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
    <nav
      ref={ref}
      tabIndex={0}
      aria-label={t("paper.slides")}
      className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3"
      data-testid="paper-filmstrip"
      onKeyDown={(e) => {
        if ((e.key === "f" || e.key === "F") && onPresent !== undefined) {
          e.preventDefault();
          onPresent();
        }
      }}
    >
      {slides.map((s, i) => (
        <RowButton
          current={i === current}
          className="items-start p-1"
          key={`${i}-${s.pos}`}
          data-slide-index={i}
          onClick={() => onPick(i)}
          aria-current={i === current ? "true" : undefined}
          aria-label={`${i + 1}. ${s.title}`}
        >
          <span className="w-4 shrink-0 pt-0.5 text-[11px] text-ink tabular-nums">{i + 1}</span>
          <span className="paper-thumb">
            <SlideFace slide={s} />
          </span>
        </RowButton>
      ))}
    </nav>
  );
}
