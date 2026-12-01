import * as React from "react";
import { baseKeymap, chainCommands, exitCode } from "prosemirror-commands";
import { keymap } from "prosemirror-keymap";
import { EditorState, TextSelection } from "prosemirror-state";
import { EditorView } from "prosemirror-view";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  LeftToRightListBulletIcon,
  LeftToRightListNumberIcon,
  SourceCodeIcon,
  TextBoldIcon,
  TextItalicIcon,
} from "@hugeicons/core-free-icons";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { fromMdast } from "@/mdx/from-mdast";
import { schema } from "@/mdx/schema";
import { toMdx } from "@/mdx/to-mdx";
import { loadMdx, parseMdx } from "@/mdx/wasm";
import {
  hardBreak,
  markdownRules,
  markActive,
  setStyle,
  splitItem,
  styleAt,
  toggle,
  toggleList,
} from "@/cloud/office/paper/commands";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { MessageKey } from "@/lib/i18n";
import "./rich-composer.css";

/* Compact Issues/Chat composer: the same ProseMirror schema, input rules
 * and MDX round-trip as LosOS Office (paper/commands.ts, mdx/), so a
 * heading, bold, a list or a table looks like itself while the stored
 * value stays Markdown/MDX. Mentions stay in that stored text (chips are
 * drawn by mention-field when wasm is missing; here a link or Matrix ID
 * is still the Markdown the picker wrote). */

export interface RichComposerHandle {
  readonly node: HTMLDivElement;
  value: string;
  selectionStart: number;
  selectionEnd: number;
  setSelectionRange(start: number, end?: number): void;
  focus(): void;
  blur(): void;
  getBoundingClientRect(): DOMRect;
  setAttribute(name: string, value: string): void;
  removeAttribute(name: string): void;
}

export interface RichComposerProps {
  value: string;
  onChange: (value: string) => void;
  onKeyDown?: (event: React.KeyboardEvent<HTMLDivElement>) => void;
  onSelect?: () => void;
  onBlur?: () => void;
  onPaste?: (event: React.ClipboardEvent<HTMLDivElement>) => void;
  names?: ReadonlyMap<string, string>;
  placeholder?: string;
  "aria-label"?: string;
  rows?: number;
  autoFocus?: boolean;
  disabled?: boolean;
  className?: string;
}

const STYLES: ReadonlyArray<readonly [number, MessageKey]> = [
  [0, "office.style.normal"],
  [1, "office.style.heading1"],
  [2, "office.style.heading2"],
  [3, "office.style.heading3"],
];

function plainDoc(text: string) {
  const blocks = (text === "" ? [""] : text.split(/\n\n/)).map((chunk) => {
    const line = chunk.replace(/\n/g, " ");
    return schema.node("paragraph", null, line === "" ? undefined : [schema.text(line)]);
  });
  return schema.node("doc", null, blocks);
}

function readDoc(text: string) {
  if (richComposerReady()) {
    const source = text === "" ? "\n" : text;
    return fromMdast(parseMdx(source, "mdx").tree, source);
  }
  return plainDoc(text);
}

function writeDoc(state: EditorState): string {
  try {
    return toMdx(state.doc).replace(/^\n+/, "").replace(/\n+$/, "\n");
  } catch {
    return "";
  }
}

/** True when losos-mdx actually parsed a heading, not the CI stub `{}`. */
export function richComposerReady(): boolean {
  try {
    const { tree } = parseMdx("# hi", "mdx");
    return (tree.children ?? []).some((c) => c.type === "heading" || c.type === "paragraph");
  } catch {
    return false;
  }
}

export function loadRichComposer(): Promise<boolean> {
  return loadMdx().then(
    () => true,
    () => false,
  );
}

export const RichComposer = React.forwardRef<RichComposerHandle, RichComposerProps>(function RichComposer(
  { value, onChange, onKeyDown, onSelect, onBlur, onPaste, placeholder, rows = 3, autoFocus, disabled, className, ...rest },
  ref,
) {
  const t = useT();
  const host = React.useRef<HTMLDivElement>(null);
  const viewRef = React.useRef<EditorView | null>(null);
  const last = React.useRef(value);
  const emit = React.useRef(onChange);
  emit.current = onChange;
  const onSelectRef = React.useRef(onSelect);
  onSelectRef.current = onSelect;
  const onKeyDownRef = React.useRef(onKeyDown);
  onKeyDownRef.current = onKeyDown;
  const [, setTick] = React.useState(0);

  const markdownOf = React.useCallback((): string => {
    const view = viewRef.current;
    return view === null ? last.current : writeDoc(view.state);
  }, []);

  const markdownOffset = React.useCallback((): number => {
    const view = viewRef.current;
    if (view === null) return last.current.length;
    const { from } = view.state.selection;
    try {
      const cut = view.state.doc.cut(0, from);
      return toMdx(schema.node("doc", null, cut.content.size === 0 ? [schema.node("paragraph")] : cut.content)).length;
    } catch {
      return markdownOf().length;
    }
  }, [markdownOf]);

  const applyMarkdown = React.useCallback((next: string, at?: number) => {
    const view = viewRef.current;
    if (view === null) return;
    let doc;
    try {
      doc = readDoc(next);
    } catch {
      return;
    }
    const tr = view.state.tr.replaceWith(0, view.state.doc.content.size, doc.content);
    const end = tr.doc.content.size;
    const pos = Math.min(Math.max(1, at ?? end - 1), end - 1);
    tr.setSelection(TextSelection.create(tr.doc, pos));
    view.dispatch(tr);
    last.current = next;
  }, []);

  React.useImperativeHandle(
    ref,
    () => ({
      get node(): HTMLDivElement {
        return (viewRef.current?.dom as HTMLDivElement | undefined) ?? host.current!;
      },
      get value(): string {
        return markdownOf();
      },
      set value(next: string) {
        last.current = next;
        emit.current(next);
        applyMarkdown(next);
      },
      get selectionStart(): number {
        return markdownOffset();
      },
      get selectionEnd(): number {
        return markdownOffset();
      },
      setSelectionRange(start: number): void {
        applyMarkdown(markdownOf(), start);
      },
      focus(): void {
        viewRef.current?.focus();
      },
      blur(): void {
        viewRef.current?.dom.blur();
      },
      getBoundingClientRect(): DOMRect {
        return viewRef.current?.dom.getBoundingClientRect() ?? host.current?.getBoundingClientRect() ?? new DOMRect();
      },
      setAttribute(name: string, next: string): void {
        viewRef.current?.dom.setAttribute(name, next);
      },
      removeAttribute(name: string): void {
        viewRef.current?.dom.removeAttribute(name);
      },
    }),
    [applyMarkdown, markdownOf, markdownOffset],
  );

  React.useEffect(() => {
    const mount = host.current;
    if (mount === null) return;
    let doc;
    try {
      doc = readDoc(value);
    } catch {
      doc = schema.node("doc", null, [schema.node("paragraph")]);
    }
    const state = EditorState.create({
      doc,
      plugins: [
        markdownRules(),
        keymap({
          "Mod-b": toggle("strong"),
          "Mod-i": toggle("em"),
          "Mod-e": toggle("code"),
          "Mod-Alt-1": setStyle(1),
          "Mod-Alt-2": setStyle(2),
          "Mod-Alt-3": setStyle(3),
          "Mod-0": setStyle(0),
          "Mod-Shift-7": toggleList("numbers"),
          "Mod-Shift-8": toggleList("bullets"),
          "Shift-Enter": hardBreak,
          Enter: chainCommands(splitItem, exitCode),
        }),
        keymap(baseKeymap),
      ],
    });
    let view: EditorView;
    view = new EditorView(mount, {
      state,
      editable: () => disabled !== true,
      attributes: {
        class: cn(
          "mdx-document rich-composer-doc min-w-0 flex-1 outline-none",
          "text-sm leading-snug text-ink [overflow-wrap:anywhere]",
        ),
        role: "textbox",
        "aria-multiline": "true",
        "aria-label": rest["aria-label"] ?? "",
        "aria-placeholder": placeholder ?? "",
        "aria-autocomplete": "list",
        "data-placeholder": placeholder ?? "",
        "data-slot": "mention-field",
        spellcheck: "true",
      },
      handleDOMEvents: {
        paste: (_v, event) => {
          onPaste?.(event as unknown as React.ClipboardEvent<HTMLDivElement>);
          return event.defaultPrevented;
        },
        blur: () => {
          onBlur?.();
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
      },
      handleKeyDown: (_v, event) => {
        const synthetic = event as unknown as React.KeyboardEvent<HTMLDivElement>;
        onKeyDownRef.current?.(synthetic);
        return synthetic.defaultPrevented === true;
      },
      dispatchTransaction: (tr) => {
        const next = view.state.apply(tr);
        view.updateState(next);
        if (tr.docChanged) {
          const md = writeDoc(next);
          last.current = md;
          emit.current(md);
        }
        if (tr.selectionSet || tr.docChanged) onSelectRef.current?.();
        view.dom.classList.toggle("is-empty", view.state.doc.textContent.length === 0);
        view.dom.setAttribute("data-value", writeDoc(view.state));
        setTick((n) => n + 1);
      },
    });
    viewRef.current = view;
    view.dom.setAttribute("data-value", writeDoc(view.state));
    if (autoFocus === true) view.focus();
    return () => {
      view.destroy();
      viewRef.current = null;
    };
    // The editor is created once; outside value changes go through the effect below.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  React.useEffect(() => {
    const view = viewRef.current;
    if (view === null) return;
    view.setProps({ editable: () => disabled !== true });
  }, [disabled]);

  React.useEffect(() => {
    const view = viewRef.current;
    if (view === null) return;
    if (value === last.current) {
      view.dom.setAttribute("data-value", value);
      return;
    }
    applyMarkdown(value);
    view.dom.setAttribute("data-value", value);
  }, [value, applyMarkdown]);

  const view = viewRef.current;
  const state = view?.state ?? null;
  const run = (cmd: (s: EditorState, d?: (tr: import("prosemirror-state").Transaction) => void, v?: EditorView) => boolean) => {
    if (view === null || disabled === true) return;
    cmd(view.state, (tr) => view.dispatch(tr), view);
    view.focus();
  };

  return (
    <div
      className={cn(
        "flex min-w-0 flex-col overflow-hidden rounded-control border border-line bg-surface",
        "transition-[border-color,box-shadow] duration-150",
        "hover:border-muted/60 focus-within:border-accent focus-within:ring-2 focus-within:ring-accent/35",
        disabled === true && "cursor-not-allowed bg-sunk text-faint",
        className,
      )}
      data-testid="rich-composer"
    >
      <div className="flex flex-wrap items-center gap-0.5 border-b border-line px-1 py-0.5" data-testid="rich-composer-toolbar">
        <NativeSelect
          aria-label={t("office.tool.style")}
          className="h-7 w-[9.5rem] text-[12px] [&_select]:h-7"
          value={String(state === null ? 0 : styleAt(state))}
          disabled={disabled === true}
          onChange={(e) => run(setStyle(Number(e.target.value)))}
        >
          {STYLES.map(([level, key]) => (
            <NativeSelectOption key={level} value={String(level)}>
              {t(key)}
            </NativeSelectOption>
          ))}
        </NativeSelect>
        <Tool pressed={state !== null && markActive(state, "strong")} label={t("office.tool.bold")} disabled={disabled} onClick={() => run(toggle("strong"))}>
          <HugeiconsIcon icon={TextBoldIcon} size={14} strokeWidth={1.5} />
        </Tool>
        <Tool pressed={state !== null && markActive(state, "em")} label={t("office.tool.italic")} disabled={disabled} onClick={() => run(toggle("em"))}>
          <HugeiconsIcon icon={TextItalicIcon} size={14} strokeWidth={1.5} />
        </Tool>
        <Tool pressed={state !== null && markActive(state, "code")} label={t("office.md.code")} disabled={disabled} onClick={() => run(toggle("code"))}>
          <HugeiconsIcon icon={SourceCodeIcon} size={14} strokeWidth={1.5} />
        </Tool>
        <Tool label={t("office.tool.bullets")} disabled={disabled} onClick={() => run(toggleList("bullets"))}>
          <HugeiconsIcon icon={LeftToRightListBulletIcon} size={14} strokeWidth={1.5} />
        </Tool>
        <Tool label={t("office.tool.numbering")} disabled={disabled} onClick={() => run(toggleList("numbers"))}>
          <HugeiconsIcon icon={LeftToRightListNumberIcon} size={14} strokeWidth={1.5} />
        </Tool>
      </div>
      <div
        ref={host}
        className={cn("min-w-0 px-3 py-2", rows <= 2 ? "min-h-9" : rows >= 8 ? "min-h-40" : "min-h-[4.5rem]")}
      />
    </div>
  );
});

function Tool({
  label,
  pressed,
  disabled,
  onClick,
  children,
}: {
  label: string;
  pressed?: boolean;
  disabled?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      aria-pressed={pressed === true}
      disabled={disabled === true}
      onMouseDown={(e) => e.preventDefault()}
      onClick={onClick}
      className={cn(
        "inline-flex size-7 items-center justify-center rounded-control text-muted",
        "hover:bg-sunk hover:text-ink",
        pressed === true && "bg-sunk text-ink",
        disabled === true && "pointer-events-none opacity-45",
      )}
    >
      {children}
    </button>
  );
}
