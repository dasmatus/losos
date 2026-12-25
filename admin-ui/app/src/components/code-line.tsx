/* A code editor of one line, for a formula or a value: the suggestions,
 * hints and marks of code-editor.tsx in a box the size of an Input. It is
 * CodeMirror in a shadow root for the reasons told there, so its text is no
 * input's value: a test reads it as text and fills it as ever. */

import * as React from "react";
import { closeBrackets, closeBracketsKeymap } from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { bracketMatching } from "@codemirror/language";
import { Compartment, EditorState, Prec, type Extension, type TransactionSpec } from "@codemirror/state";
import { drawSelection, EditorView, keymap, placeholder as hint } from "@codemirror/view";
import { cn } from "@/lib/utils";
import { assist } from "./editor/assist";
import { flawMark } from "./editor/flaw-mark";
import type { Helper } from "./editor/helper";
import { editorLook } from "./editor/look";
import { suggestions } from "./editor/suggestions";

const lineLook = EditorView.theme({
  "&": { backgroundColor: "transparent", fontSize: "inherit" },
  ".cm-scroller": { alignItems: "center", scrollbarWidth: "none" },
  ".cm-content": { padding: "0" },
  ".cm-line": { padding: "0 var(--code-line-inset, 12px)" },
  ".cm-placeholder": { color: "var(--faint)" },
});

/** Pasted lines are put on this one. */
const oneLine = EditorState.transactionFilter.of((change) => {
  const { newDoc } = change;
  if (newDoc.lines === 1) return change;
  const breaks: TransactionSpec["changes"] = [];
  for (let line = 1; line < newDoc.lines; line += 1) {
    const { to } = newDoc.line(line);
    breaks.push({ from: to, to: to + 1, insert: to + 1 === newDoc.length ? "" : " " });
  }
  return [change, { changes: breaks, sequential: true }];
});

export interface CodeLineProps {
  value: string;
  onChange: (value: string) => void;
  /** The language; another one starts the editor again. */
  helper: Helper;
  /** The accessible name: a label's `for` does not reach a shadow root. */
  label: string;
  placeholder?: string;
  disabled?: boolean;
  invalid?: boolean;
  /** Pressed with no list of suggestions open. */
  onEnter?: () => void;
  onEscape?: () => void;
  onFocus?: () => void;
  onBlur?: () => void;
  className?: string;
}

type Shown = Pick<CodeLineProps, "label" | "placeholder" | "disabled" | "invalid">;

const shown = ({ label, placeholder = "", disabled = false, invalid = false }: Shown): Extension => [
  EditorView.editable.of(!disabled),
  EditorState.readOnly.of(disabled),
  EditorView.contentAttributes.of({ "aria-label": label, "aria-invalid": String(invalid), "aria-multiline": "false" }),
  hint(placeholder),
];

export function CodeLine(props: CodeLineProps) {
  const { value, helper, label, placeholder, disabled = false, invalid = false, className } = props;
  const hostRef = React.useRef<HTMLDivElement>(null);
  const viewRef = React.useRef<EditorView | null>(null);
  const attributes = React.useRef(new Compartment());
  const latest = React.useRef(props);
  latest.current = props;

  React.useEffect(() => {
    const host = hostRef.current;
    if (host === null) return;
    // Focusing the box focuses the line in it.
    const shadow = host.shadowRoot ?? host.attachShadow({ mode: "open", delegatesFocus: true });
    const press = (key: "onEnter" | "onEscape") => () => {
      latest.current[key]?.();
      return key === "onEnter" || latest.current[key] !== undefined;
    };
    const view = new EditorView({
      root: shadow,
      parent: shadow,
      state: EditorState.create({
        doc: latest.current.value.replaceAll("\n", " "),
        extensions: [
          oneLine,
          drawSelection(),
          history(),
          bracketMatching(),
          closeBrackets(),
          suggestions(),
          flawMark(),
          assist(helper),
          lineLook,
          editorLook,
          keymap.of([{ key: "Enter", run: press("onEnter") }, ...closeBracketsKeymap, ...historyKeymap, ...defaultKeymap]),
          // After the list and the hint, which Escape closes first.
          Prec.lowest(keymap.of([{ key: "Escape", run: press("onEscape") }])),
          attributes.current.of(shown(latest.current)),
          EditorView.domEventHandlers({
            focus: () => latest.current.onFocus?.(),
            blur: () => latest.current.onBlur?.(),
          }),
          EditorView.updateListener.of((update) => {
            const text = update.state.doc.toString();
            if (update.docChanged && text !== latest.current.value) latest.current.onChange(text);
          }),
        ],
      }),
    });
    viewRef.current = view;
    return () => {
      view.destroy();
      viewRef.current = null;
    };
  }, [helper]);

  React.useEffect(() => {
    const view = viewRef.current;
    if (view === null) return;
    const text = view.state.doc.toString();
    if (text !== value) view.dispatch({ changes: { from: 0, to: text.length, insert: value } });
  }, [value]);

  React.useEffect(() => {
    viewRef.current?.dispatch({ effects: attributes.current.reconfigure(shown({ label, placeholder, disabled, invalid })) });
  }, [disabled, invalid, label, placeholder]);

  return (
    <div
      ref={hostRef}
      data-code-line=""
      data-invalid={invalid ? "" : undefined}
      className={cn(
        "h-9 w-full min-w-0 rounded-control border border-line bg-surface text-[12.5px]",
        "transition-[border-color,box-shadow] duration-150 hover:border-muted/60",
        "focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/35",
        "data-invalid:border-crit data-invalid:ring-2 data-invalid:ring-crit/25",
        disabled && "cursor-not-allowed bg-sunk opacity-70",
        className,
      )}
    />
  );
}
