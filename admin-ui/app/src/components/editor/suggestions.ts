import {
  acceptCompletion,
  autocompletion,
  closeCompletion,
  completionKeymap,
  selectedCompletion,
  type Completion,
  type CompletionSource,
} from "@codemirror/autocomplete";
import { Prec, type Extension } from "@codemirror/state";
import { EditorView, keymap, tooltips } from "@codemirror/view";
import { suggestionIcon } from "./suggestion-icon";

/* The list of suggestions as Visual Studio Code draws it: an icon for what
 * each one is, the letters that match in the accent colour, how it is
 * written at the right, and what the chosen one means in a box beside it.
 * Tab and Enter take it. */

const look = EditorView.theme({
  // A card that moves in holds the box, and would squeeze it to its own edge.
  ".cm-tooltip": {
    width: "max-content",
    backgroundColor: "var(--surface)",
    color: "var(--ink)",
    border: "1px solid var(--line)",
    borderRadius: "6px",
    boxShadow: "0 6px 24px rgb(0 0 0 / 0.18)",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul": {
    fontFamily: "var(--font-code, ui-monospace, monospace)",
    minWidth: "min(26em, 92vw)",
    maxWidth: "min(38em, 92vw)",
    maxHeight: "22em",
    padding: "3px",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li": {
    display: "flex",
    alignItems: "center",
    gap: "6px",
    padding: "0 6px 0 4px",
    borderRadius: "4px",
    lineHeight: "22px",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li[aria-selected]": {
    backgroundColor: "var(--accent-wash)",
    color: "var(--ink)",
  },
  ".cm-suggestion-icon": { width: "16px", height: "16px", flex: "none", color: "var(--muted)" },
  ".cm-suggestion-icon[data-sort=method], .cm-suggestion-icon[data-sort=function]": { color: "var(--person-violet)" },
  ".cm-suggestion-icon[data-sort=variable], .cm-suggestion-icon[data-sort=constant], .cm-suggestion-icon[data-sort=property], .cm-suggestion-icon[data-sort=page]": {
    color: "var(--person-blue)",
  },
  ".cm-suggestion-icon[data-sort=class], .cm-suggestion-icon[data-sort=type], .cm-suggestion-icon[data-sort=colour]": { color: "var(--person-amber)" },
  ".cm-completionLabel": { flex: "none" },
  ".cm-completionMatchedText": { textDecoration: "none", fontWeight: "600", color: "var(--accent)" },
  ".cm-completionDetail": {
    marginLeft: "auto",
    paddingLeft: "1.5em",
    color: "var(--muted)",
    fontStyle: "normal",
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
  },
  ".cm-tooltip.cm-completionInfo": { padding: "0", maxWidth: "24em" },
  // With no room beside the list, the box would cover what it lists.
  ".cm-completionInfo.cm-completionInfo-left-narrow, .cm-completionInfo.cm-completionInfo-right-narrow": { display: "none" },
  ".cm-completionInfo:not(:has(.cm-describe))": { padding: "6px 10px", fontFamily: "var(--font-ui, system-ui)", fontSize: "12px" },
  ".cm-describe": { padding: "6px 10px", maxWidth: "min(34em, 88vw)", fontSize: "12px", lineHeight: "1.5" },
  ".cm-describe code": { fontFamily: "var(--font-code, ui-monospace, monospace)", overflowWrap: "anywhere" },
  ".cm-describe b": { color: "var(--accent)", fontWeight: "600" },
  ".cm-describe p": { margin: "4px 0 0", fontFamily: "var(--font-ui, system-ui)" },
});

/** Where a list may stand: a dialog cuts what goes over its edge. */
function space(view: EditorView): { top: number; left: number; bottom: number; right: number } {
  const root = view.dom.getRootNode();
  const dialog = (root instanceof ShadowRoot ? root.host : view.dom).closest("dialog");
  return dialog?.getBoundingClientRect() ?? { top: 0, left: 0, bottom: window.innerHeight, right: window.innerWidth };
}

/** Enter after a word that is already whole breaks the line. */
function passWhole(view: EditorView): boolean {
  const chosen = selectedCompletion(view.state);
  if (chosen === null || chosen.apply !== undefined) return false;
  const at = view.state.selection.main.head;
  const from = at - chosen.label.length;
  if (from >= 0 && view.state.sliceDoc(from, at) === chosen.label) closeCompletion(view);
  return false;
}

/** With `sources`, those alone are asked, and not the languages of the text. */
export function suggestions(sources?: readonly CompletionSource[]): Extension {
  return [
    autocompletion({
      ...(sources === undefined ? {} : { override: sources }),
      icons: false,
      defaultKeymap: false,
      addToOptions: [{ render: (offer: Completion) => suggestionIcon(offer.type), position: 20 }],
    }),
    // Before the keys that indent and break lines.
    Prec.highest(keymap.of([{ key: "Enter", run: passWhole }, ...completionKeymap, { key: "Tab", run: acceptCompletion }])),
    tooltips({ tooltipSpace: space }),
    look,
  ];
}
