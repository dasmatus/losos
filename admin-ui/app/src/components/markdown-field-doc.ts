import type { EditorView } from "@codemirror/view";

/** Tells the page, and its tests, what the field holds as Markdown. */
export function syncDataValue(view: EditorView): void {
  view.contentDOM.setAttribute("data-value", view.state.doc.toString());
}

/** A caret place a caller asked for, inside a text of `max` characters. */
export function clampPosition(at: number, max: number): number {
  if (!Number.isFinite(at)) return max;
  return Math.max(0, Math.min(max, Math.trunc(at)));
}
