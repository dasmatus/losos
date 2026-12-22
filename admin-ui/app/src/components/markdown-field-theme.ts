/* The chat composer's look: transparent on the composer bar, one line tall
 * until more is typed, and the caret and drawn cursor in the accent so they
 * show on the dark theme too. */

import { EditorView } from "@codemirror/view";

export const compactTheme = EditorView.theme({
  "&": {
    backgroundColor: "transparent",
    color: "var(--ink)",
    fontSize: "14.5px",
    lineHeight: "1.4",
    minWidth: "0",
  },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": {
    backgroundColor: "transparent",
    fontFamily: "inherit",
    lineHeight: "1.4",
    maxHeight: "33vh",
    minHeight: "calc(1.4em + 16px)",
    overflow: "auto",
  },
  ".cm-content": {
    backgroundColor: "transparent",
    caretColor: "var(--accent)",
    minHeight: "1.4em",
    padding: "8px 12px",
  },
  ".cm-line": { padding: "0" },
  ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--accent)" },
  ".cm-placeholder": { color: "var(--faint)" },
});
