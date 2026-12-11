/* Chat-composer Markdown input with live preview, in a shadow root. */

import * as React from "react";
import { history, historyKeymap } from "@codemirror/commands";
import { syntaxHighlighting } from "@codemirror/language";
import { Compartment, EditorSelection, EditorState, Prec, type Extension } from "@codemirror/state";
import { drawSelection, EditorView, keymap, placeholder } from "@codemirror/view";
import type { MentionFieldHandle, MentionFieldProps } from "@/components/mention-field";
import { liveMarkdown, liveMarkdownKeymap, liveMarkdownTheme, setMentionNames } from "@/components/live-markdown";
import { markdownHighlight } from "@/lib/markdown-highlight";
import { cn } from "@/lib/utils";

export type MarkdownFieldProps = MentionFieldProps;

const EMPTY_NAMES: ReadonlyMap<string, string> = new Map();

const compactTheme = EditorView.theme({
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
  ".cm-placeholder": { color: "var(--faint)" },
});

function disabledExtensions(disabled: boolean): Extension {
  return [EditorView.editable.of(!disabled), EditorState.readOnly.of(disabled)];
}

function syncDataValue(view: EditorView): void {
  view.contentDOM.setAttribute("data-value", view.state.doc.toString());
}

function clampPosition(at: number, max: number): number {
  if (!Number.isFinite(at)) return max;
  return Math.max(0, Math.min(max, Math.trunc(at)));
}

export const MarkdownField = React.forwardRef<MentionFieldHandle, MarkdownFieldProps>(function MarkdownField(props, ref) {
  const hostRef = React.useRef<HTMLDivElement>(null);
  const viewRef = React.useRef<EditorView | null>(null);
  const last = React.useRef(props.value);
  const programmatic = React.useRef(false);
  const editable = React.useRef(new Compartment());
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
          placeholder(props.placeholder ?? ""),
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
            "aria-label": props["aria-label"] ?? "",
            "aria-placeholder": props.placeholder ?? "",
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
    const view = viewRef.current;
    if (view === null) return;
    const current = view.state.doc.toString();
    if (current === props.value) {
      last.current = props.value;
      syncDataValue(view);
      return;
    }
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
      className={cn(
        "w-full min-w-0 overflow-hidden rounded-control border border-line bg-surface",
        "transition-[border-color,box-shadow] duration-150",
        "hover:border-muted/60 focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/35",
        disabled && "cursor-not-allowed bg-sunk text-faint",
        props.className,
      )}
    />
  );
});
