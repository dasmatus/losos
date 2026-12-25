/* A code editor with completions, for the files of a hand-written widget
 * and the source of an app (src/apps/).
 *
 * CodeMirror 6, not Monaco, because of the admin page's CSP (`style-src
 * 'self'`, modules/containers.nix): Monaco writes its theme into `<style>`
 * elements it creates at runtime, which that policy refuses, and it wants
 * web workers besides. CodeMirror's styles go through style-mod, which uses
 * a constructable stylesheet (a CSSOM write the policy allows) when the
 * editor lives in a shadow root and a `<style>` element otherwise. So the
 * editor is mounted in a shadow root of its own, and the page's classes do
 * not reach inside: everything visible in there is editor/code-surface.ts,
 * drawn from the box's colour variables, which do inherit through the boundary.
 *
 * ID references do not cross a shadow boundary either, so the editor is
 * named with `aria-label`, not `aria-labelledby`.
 */

import * as React from "react";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { Compartment, EditorState } from "@codemirror/state";
import { EditorView, keymap, placeholder as emptyText } from "@codemirror/view";
import { cn } from "@/lib/utils";
import { languageExtension, type EditorLanguage } from "./code-editor-languages";
import { codeSurface } from "./editor/code-surface";
import { showFlaws, type EditorFlaw } from "./editor/flaw-mark";

export interface CodeEditorProps {
  value: string;
  onChange: (value: string) => void;
  language: EditorLanguage;
  /** The accessible name; see the header for why not an id. */
  label: string;
  /** What an empty editor shows, such as how a file begins. */
  placeholder?: string;
  /** Names of the other files, offered where a file can be named. */
  files?: readonly string[];
  disabled?: boolean;
  invalid?: boolean;
  /** A mistake the caller found; the same object as long as it stands. */
  flaw?: EditorFlaw | null;
  className?: string;
}

export function CodeEditor({
  value,
  onChange,
  language,
  label,
  placeholder,
  files = [],
  disabled = false,
  invalid = false,
  flaw,
  className,
}: CodeEditorProps) {
  const hostRef = React.useRef<HTMLDivElement>(null);
  const viewRef = React.useRef<EditorView | null>(null);
  const onChangeRef = React.useRef(onChange);
  onChangeRef.current = onChange;
  const filesRef = React.useRef(files);
  filesRef.current = files;
  // What was typed and has not come back as `value` yet.
  const toldRef = React.useRef<string[]>([]);
  const editable = React.useRef(new Compartment());
  const attributes = React.useRef(new Compartment());

  /* One editor per mount; the caller keys this component by file, so a
   * different file is a different editor with its own undo history. */
  React.useEffect(() => {
    const host = hostRef.current;
    if (host === null) return;
    // Strict mode mounts twice, and a host keeps its shadow root.
    const shadow = host.shadowRoot ?? host.attachShadow({ mode: "open" });
    const view = new EditorView({
      root: shadow,
      parent: shadow,
      state: EditorState.create({
        doc: value,
        extensions: [
          codeSurface(),
          history(),
          keymap.of([...historyKeymap, ...defaultKeymap, indentWithTab]),
          placeholder === undefined ? [] : emptyText(placeholder),
          languageExtension(language, () => filesRef.current),
          editable.current.of([EditorView.editable.of(!disabled), EditorState.readOnly.of(disabled)]),
          attributes.current.of(
            EditorView.contentAttributes.of({ "aria-label": label, "aria-invalid": String(invalid) }),
          ),
          EditorView.updateListener.of((update) => {
            if (!update.docChanged) return;
            const text = update.state.doc.toString();
            toldRef.current.push(text);
            onChangeRef.current(text);
          }),
        ],
      }),
    });
    viewRef.current = view;
    return () => {
      view.destroy();
      viewRef.current = null;
    };
    // The language is fixed for the life of the editor; value, label and
    // the flags are followed by the effects below.
  }, [language]);

  // A value from outside (a build that finished) replaces the text. One the
  // editor told itself does not: a letter may have been typed since.
  React.useEffect(() => {
    const view = viewRef.current;
    if (view === null) return;
    const echo = toldRef.current.indexOf(value);
    toldRef.current.splice(0, echo === -1 ? toldRef.current.length : echo + 1);
    if (echo !== -1) return;
    const current = view.state.doc.toString();
    if (current !== value) {
      view.dispatch({ changes: { from: 0, to: current.length, insert: value } });
    }
  }, [value]);

  React.useEffect(() => {
    if (viewRef.current !== null && flaw !== undefined) showFlaws(viewRef.current, flaw === null ? [] : [flaw]);
  }, [flaw]);

  React.useEffect(() => {
    viewRef.current?.dispatch({
      effects: [
        editable.current.reconfigure([
          EditorView.editable.of(!disabled),
          EditorState.readOnly.of(disabled),
        ]),
        attributes.current.reconfigure(
          EditorView.contentAttributes.of({ "aria-label": label, "aria-invalid": String(invalid) }),
        ),
      ],
    });
  }, [disabled, label, invalid]);

  return (
    <div
      ref={hostRef}
      data-testid="code-editor"
      data-invalid={invalid ? "" : undefined}
      className={cn(
        "h-80 rounded-control border border-line bg-surface",
        "focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/35",
        "data-invalid:border-crit",
        disabled && "opacity-70",
        className,
      )}
    />
  );
}
