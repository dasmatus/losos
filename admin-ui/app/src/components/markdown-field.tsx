/* Chat-composer Markdown input with live preview, in a shadow root. */

import * as React from "react";
import { history, historyKeymap } from "@codemirror/commands";
import { syntaxHighlighting } from "@codemirror/language";
import { Compartment, EditorSelection, EditorState, Prec } from "@codemirror/state";
import { drawSelection, EditorView, keymap } from "@codemirror/view";
import type { MentionFieldHandle, MentionFieldProps } from "@/components/mention-field";
import { liveMarkdown, liveMarkdownKeymap, liveMarkdownTheme, setMentionNames } from "@/components/live-markdown";
import { markdownHighlight } from "@/lib/markdown-highlight";
import { cn } from "@/lib/utils";
import { clampPosition, syncDataValue } from "./markdown-field-doc";
import { Echoes } from "./markdown-field-echo";
import { disabledExtensions, hintExtensions } from "./markdown-field-hint";
import { compactTheme } from "./markdown-field-theme";

export type MarkdownFieldProps = MentionFieldProps;

const EMPTY_NAMES: ReadonlyMap<string, string> = new Map();

export const MarkdownField = React.forwardRef<MentionFieldHandle, MarkdownFieldProps>(function MarkdownField(props, ref) {
  const hostRef = React.useRef<HTMLDivElement>(null);
  const viewRef = React.useRef<EditorView | null>(null);
  const last = React.useRef(props.value);
  const programmatic = React.useRef(false);
  const echoes = React.useRef(new Echoes());
  const editable = React.useRef(new Compartment());
  const hint = React.useRef(new Compartment());
  const emit = React.useRef(props.onChange);
  emit.current = props.onChange;
  const onKeyDownRef = React.useRef(props.onKeyDown);
  onKeyDownRef.current = props.onKeyDown;
  const onSelectRef = React.useRef(props.onSelect);
  onSelectRef.current = props.onSelect;
  const onBlurRef = React.useRef(props.onBlur);
  onBlurRef.current = props.onBlur;
  const onPasteRef = React.useRef(props.onPaste);
  onPasteRef.current = props.onPaste;

  const replaceAll = React.useCallback((next: string): void => {
    const view = viewRef.current;
    if (view === null) {
      last.current = next;
      return;
    }
    const current = view.state.doc.toString();
    if (current !== next) {
      const wasProgrammatic = programmatic.current;
      programmatic.current = true;
      try {
        view.dispatch({
          changes: { from: 0, to: view.state.doc.length, insert: next },
          selection: EditorSelection.cursor(next.length),
        });
      } finally {
        programmatic.current = wasProgrammatic;
      }
    }
    last.current = next;
    syncDataValue(view);
  }, []);

  React.useEffect(() => {
    const host = hostRef.current;
    if (host === null) return;
    const shadow = host.shadowRoot ?? host.attachShadow({ mode: "open" });
    const keydown = (event: KeyboardEvent, _view: EditorView): boolean => {
      Object.defineProperty(event, "nativeEvent", { value: event });
      onKeyDownRef.current?.(event as unknown as React.KeyboardEvent<HTMLDivElement>);
      return event.defaultPrevented;
    };
    const paste = (event: ClipboardEvent, _view: EditorView): boolean => {
      onPasteRef.current?.(event as unknown as React.ClipboardEvent<HTMLDivElement>);
      return event.defaultPrevented;
    };
    const view = new EditorView({
      root: shadow,
      parent: shadow,
      state: EditorState.create({
        doc: props.value,
        extensions: [
          history(),
          drawSelection(),
          EditorView.lineWrapping,
          hint.current.of(hintExtensions(props.placeholder, props["aria-label"])),
          liveMarkdown({ names: props.names ?? EMPTY_NAMES }),
          liveMarkdownTheme,
          syntaxHighlighting(markdownHighlight),
          compactTheme,
          keymap.of(historyKeymap),
          keymap.of(liveMarkdownKeymap),
          editable.current.of(disabledExtensions(props.disabled === true)),
          EditorView.contentAttributes.of({
            role: "textbox",
            "aria-multiline": "true",
            "aria-autocomplete": "list",
            "data-slot": "mention-field",
            spellcheck: "true",
            autocapitalize: "sentences",
          }),
          Prec.highest(EditorView.domEventHandlers({ keydown })),
          EditorView.domEventHandlers({
            paste,
            blur: () => {
              onBlurRef.current?.();
              return false;
            },
            keyup: () => {
              onSelectRef.current?.();
              return false;
            },
            mouseup: () => {
              onSelectRef.current?.();
              return false;
            },
          }),
          EditorView.updateListener.of((update) => {
            syncDataValue(update.view);
            if (update.docChanged && !programmatic.current) {
              const next = update.state.doc.toString();
              last.current = next;
              echoes.current.sent(next);
              emit.current(next);
            }
            if (update.selectionSet || update.docChanged) onSelectRef.current?.();
          }),
        ],
      }),
    });
    viewRef.current = view;
    last.current = props.value;
    syncDataValue(view);
    if (props.autoFocus === true) view.focus();
    return () => {
      view.destroy();
      viewRef.current = null;
    };
  }, []);

  React.useEffect(() => {
    viewRef.current?.dispatch({ effects: hint.current.reconfigure(hintExtensions(props.placeholder, props["aria-label"])) });
  }, [props.placeholder, props["aria-label"]]);

  React.useEffect(() => {
    const view = viewRef.current;
    if (view === null) return;
    if (echoes.current.returned(props.value) || view.state.doc.toString() === props.value) return syncDataValue(view);
    replaceAll(props.value);
  }, [props.value, replaceAll]);

  React.useEffect(() => {
    viewRef.current?.dispatch({ effects: editable.current.reconfigure(disabledExtensions(props.disabled === true)) });
  }, [props.disabled]);

  React.useEffect(() => {
    const view = viewRef.current;
    if (view === null) return;
    setMentionNames(view, props.names ?? EMPTY_NAMES);
  }, [props.names]);

  React.useImperativeHandle(
    ref,
    () => ({
      get node(): HTMLDivElement {
        return hostRef.current!;
      },
      get value(): string {
        return viewRef.current?.state.doc.toString() ?? last.current;
      },
      set value(next: string) {
        replaceAll(next);
        emit.current(next);
      },
      get selectionStart(): number {
        return viewRef.current?.state.selection.main.from ?? last.current.length;
      },
      get selectionEnd(): number {
        return viewRef.current?.state.selection.main.to ?? last.current.length;
      },
      setSelectionRange(start: number, end: number): void {
        const view = viewRef.current;
        if (view === null) return;
        const max = view.state.doc.length;
        const anchor = clampPosition(start, max);
        const head = clampPosition(end, max);
        view.dispatch({ selection: EditorSelection.range(anchor, head) });
        syncDataValue(view);
      },
      focus(): void {
        viewRef.current?.focus();
      },
      blur(): void {
        viewRef.current?.contentDOM.blur();
      },
      getBoundingClientRect(): DOMRect {
        return viewRef.current?.dom.getBoundingClientRect() ?? hostRef.current?.getBoundingClientRect() ?? new DOMRect();
      },
      setAttribute(name: string, value: string): void {
        viewRef.current?.contentDOM.setAttribute(name, value);
      },
      removeAttribute(name: string): void {
        viewRef.current?.contentDOM.removeAttribute(name);
      },
    }),
    [replaceAll],
  );

  const disabled = props.disabled === true;
  return (
    <div
      ref={hostRef}
      onMouseDown={(event) => {
        // A press below the last line of a tall box, outside the editor.
        if (event.nativeEvent.composedPath()[0] !== hostRef.current) return;
        event.preventDefault();
        viewRef.current?.focus();
      }}
      className={cn(
        "w-full min-w-0 overflow-hidden rounded-control border border-line bg-surface",
        "transition-[border-color,box-shadow] duration-150",
        "hover:border-muted/60 focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/35",
        disabled && "cursor-not-allowed bg-sunk opacity-60",
        props.className,
      )}
    />
  );
});
