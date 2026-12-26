import { markdown } from "@codemirror/lang-markdown";
import { syntaxHighlighting } from "@codemirror/language";
import type { Extension } from "@codemirror/state";
import { drawSelection, EditorView } from "@codemirror/view";
import { markdownHighlight } from "@/lib/markdown-highlight";

/* How a file of words looks while it is edited: Markdown, in the font the
 * pages are read in. */

const theme = EditorView.theme({
  "&": {
    height: "100%",
    color: "var(--ink)",
    backgroundColor: "var(--surface)",
    fontSize: "15px",
  },
  // Cut here and not on the box around it, which would cut the lists that
  // open over its edge too.
  "&, .cm-scroller": { borderRadius: "inherit" },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": {
    fontFamily: "var(--font-ui)",
    lineHeight: "1.65",
  },
  // Room above the first line for a name beside someone's caret.
  ".cm-content": { padding: "22px 0 48px", caretColor: "var(--accent)" },
  ".cm-line": { padding: "0 28px" },
  ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--accent)", borderLeftWidth: "2px" },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, ::selection": {
    backgroundColor: "var(--accent-wash)",
  },
  ".cm-placeholder": { color: "var(--faint)" },
});

export function proseSurface(): Extension {
  return [drawSelection(), EditorView.lineWrapping, markdown(), syntaxHighlighting(markdownHighlight), theme];
}
