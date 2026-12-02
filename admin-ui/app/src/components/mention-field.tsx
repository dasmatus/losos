import * as React from "react";
import { MentionChip } from "@/components/mention-chip";
import { loadRichComposer, RichComposer } from "@/components/rich-composer";
import { mentionSegments, mentionText, type Mention } from "@/lib/mentions";
import { cn } from "@/lib/utils";

/* A multiline box that stores Markdown (or Matrix IDs) the way a textarea
 * would, but draws complete @ tags as chips: a face, a file-type glyph, a
 * name. Backspace on a chip removes the whole tag. The picker
 * (mention-picker.tsx) still talks to this through the same value, caret
 * and key surface a textarea has. */

export interface MentionFieldHandle {
  readonly node: HTMLDivElement;
  value: string;
  selectionStart: number;
  selectionEnd: number;
  setSelectionRange(start: number, end: number): void;
  focus(): void;
  blur(): void;
  getBoundingClientRect(): DOMRect;
  setAttribute(name: string, value: string): void;
  removeAttribute(name: string): void;
}

export interface MentionFieldProps {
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

function serialize(root: HTMLElement): string {
  let out = "";
  const walk = (node: Node): void => {
    if (node.nodeType === Node.TEXT_NODE) {
      out += node.textContent ?? "";
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return;
    const el = node as HTMLElement;
    if (el.dataset.mentionRaw !== undefined) {
      out += el.dataset.mentionRaw;
      return;
    }
    if (el.tagName === "BR") {
      out += "\n";
      return;
    }
    if ((el.tagName === "DIV" || el.tagName === "P") && out !== "" && !out.endsWith("\n")) out += "\n";
    for (const child of [...el.childNodes]) walk(child);
  };
  for (const child of [...root.childNodes]) walk(child);
  return out.replace(/\u00a0/g, " ");
}

function markdownOffset(root: HTMLElement, node: Node, offset: number): number {
  const range = document.createRange();
  range.setStart(root, 0);
  try {
    range.setEnd(node, offset);
  } catch {
    return serialize(root).length;
  }
  const probe = document.createElement("div");
  probe.append(range.cloneContents());
  return serialize(probe).length;
}

function caretOffset(root: HTMLElement): number {
  const sel = window.getSelection();
  if (sel === null || sel.rangeCount === 0 || !root.contains(sel.anchorNode)) return serialize(root).length;
  return markdownOffset(root, sel.anchorNode!, sel.anchorOffset);
}

function placeCaret(root: HTMLElement, at: number): void {
  const sel = window.getSelection();
  if (sel === null) return;
  let left = at;
  const walk = (node: Node): boolean => {
    if (node.nodeType === Node.TEXT_NODE) {
      const text = node.textContent ?? "";
      if (left <= text.length) {
        const range = document.createRange();
        range.setStart(node, left);
        range.collapse(true);
        sel.removeAllRanges();
        sel.addRange(range);
        return true;
      }
      left -= text.length;
      return false;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return false;
    const el = node as HTMLElement;
    if (el.dataset.mentionRaw !== undefined) {
      const raw = el.dataset.mentionRaw;
      if (left <= raw.length) {
        const range = document.createRange();
        range.setStartAfter(el);
        range.collapse(true);
        sel.removeAllRanges();
        sel.addRange(range);
        return true;
      }
      left -= raw.length;
      return false;
    }
    if (el.tagName === "BR") {
      if (left <= 1) {
        const range = document.createRange();
        range.setStartAfter(el);
        range.collapse(true);
        sel.removeAllRanges();
        sel.addRange(range);
        return true;
      }
      left -= 1;
      return false;
    }
    for (const child of [...el.childNodes]) {
      if (walk(child)) return true;
    }
    return false;
  };
  for (const child of [...root.childNodes]) {
    if (walk(child)) return;
  }
  const range = document.createRange();
  range.selectNodeContents(root);
  range.collapse(false);
  sel.removeAllRanges();
  sel.addRange(range);
}

function chipBeforeCaret(root: HTMLElement): HTMLElement | null {
  const sel = window.getSelection();
  if (sel === null || sel.rangeCount === 0 || !sel.isCollapsed) return null;
  const node = sel.anchorNode;
  if (node === null) return null;
  const offset = sel.anchorOffset;
  if (!(node.nodeType === Node.TEXT_NODE && offset === 0) && !(node.nodeType === Node.ELEMENT_NODE && offset === 0)) return null;
  let prev: Node | null = node.previousSibling;
  if (prev === null && node.parentNode !== null && node.parentNode !== root) prev = node.parentNode.previousSibling;
  if (prev !== null && prev.nodeType === Node.ELEMENT_NODE && (prev as HTMLElement).dataset.mentionRaw !== undefined) {
    return prev as HTMLElement;
  }
  return null;
}

function namedPerson(mention: Mention, names: ReadonlyMap<string, string> | undefined): Mention {
  if (mention.kind !== "person" || mention.matrixId === undefined || names === undefined) return mention;
  const label = names.get(mention.matrixId);
  if (label === undefined || label === "") return mention;
  return { ...mention, label, person: { ...mention.person, displayName: label } };
}

export const MentionField = React.forwardRef<MentionFieldHandle, MentionFieldProps>(function MentionField(props, ref) {
  const [rich, setRich] = React.useState(false);
  React.useEffect(() => {
    let live = true;
    void loadRichComposer().then((ok) => {
      if (live) setRich(ok);
    });
    return () => {
      live = false;
    };
  }, []);
  if (rich) return <RichComposer ref={ref} {...props} />;
  return <ChipField ref={ref} {...props} />;
});

const ChipField = React.forwardRef<MentionFieldHandle, MentionFieldProps>(function ChipField(
  { value, onChange, onKeyDown, onSelect, onBlur, onPaste, names, placeholder, rows = 3, autoFocus, disabled, className, ...rest },
  ref,
) {
  const box = React.useRef<HTMLDivElement>(null);
  const caret = React.useRef<number | null>(null);
  const emit = React.useRef(onChange);
  emit.current = onChange;

  React.useImperativeHandle(ref, () => ({
    get node(): HTMLDivElement {
      return box.current!;
    },
    get value(): string {
      return box.current === null ? value : serialize(box.current);
    },
    get selectionStart(): number {
      return box.current === null ? value.length : caretOffset(box.current);
    },
    get selectionEnd(): number {
      return box.current === null ? value.length : caretOffset(box.current);
    },
    setSelectionRange(start: number, _end?: number): void {
      if (box.current === null) return;
      caret.current = start;
      placeCaret(box.current, start);
    },
    focus(): void {
      box.current?.focus();
    },
    blur(): void {
      box.current?.blur();
    },
    getBoundingClientRect(): DOMRect {
      return box.current?.getBoundingClientRect() ?? new DOMRect();
    },
    setAttribute(name: string, next: string): void {
      box.current?.setAttribute(name, next);
    },
    removeAttribute(name: string): void {
      box.current?.removeAttribute(name);
    },
  }), [value]);

  React.useLayoutEffect(() => {
    const el = box.current;
    if (el === null || caret.current === null) return;
    placeCaret(el, caret.current);
  }, [value]);

  const onInput = (): void => {
    if (box.current === null) return;
    caret.current = caretOffset(box.current);
    emit.current(serialize(box.current));
    onSelect?.();
  };

  return (
    <div
      ref={box}
      role="textbox"
      aria-multiline="true"
      aria-label={rest["aria-label"]}
      aria-placeholder={placeholder}
      aria-autocomplete="list"
      data-placeholder={placeholder}
      data-slot="mention-field"
      data-value={value}
      contentEditable={disabled === true ? false : "true"}
      suppressContentEditableWarning
      autoFocus={autoFocus}
      className={cn(
        "w-full min-w-0 overflow-y-auto rounded-control border border-line bg-surface px-3 py-2",
        "text-sm leading-snug text-ink whitespace-pre-wrap [overflow-wrap:anywhere]",
        "transition-[border-color,box-shadow] duration-150",
        "hover:border-muted/60",
        "focus-visible:border-accent focus-visible:outline-none",
        "focus-visible:ring-2 focus-visible:ring-accent/35",
        "empty:before:pointer-events-none empty:before:text-faint empty:before:content-[attr(data-placeholder)]",
        rows <= 2 ? "min-h-9" : rows >= 8 ? "min-h-40" : "min-h-[4.5rem]",
        disabled === true && "cursor-not-allowed bg-sunk text-faint",
        className,
      )}
      onInput={onInput}
      onKeyUp={() => onSelect?.()}
      onMouseUp={() => onSelect?.()}
      onClick={() => onSelect?.()}
      onBlur={() => {
        if (box.current !== null) emit.current(serialize(box.current));
        onBlur?.();
      }}
      onPaste={(event) => {
        onPaste?.(event);
        if (event.defaultPrevented) return;
        event.preventDefault();
        document.execCommand("insertText", false, event.clipboardData.getData("text/plain"));
      }}
      onKeyDown={(event) => {
        onKeyDown?.(event);
        if (event.defaultPrevented) return;
        if (event.key === "Backspace" && box.current !== null) {
          const chip = chipBeforeCaret(box.current);
          if (chip !== null) {
            event.preventDefault();
            chip.remove();
            onInput();
          }
        }
      }}
    >
      <Chips value={value} caret={caret.current ?? undefined} names={names} />
    </div>
  );
});

function Chips({
  value,
  caret,
  names,
}: {
  value: string;
  caret?: number;
  names?: ReadonlyMap<string, string>;
}) {
  const parts = mentionSegments(value, caret);
  if (parts.length === 0) return null;
  return (
    <>
      {parts.map((part, i) =>
        part.kind === "text" ? (
          <React.Fragment key={`t${i}`}>{part.text}</React.Fragment>
        ) : (
          <span key={`c${i}${part.raw}`} data-mention-raw={part.raw} contentEditable={false} className="mx-0.5 inline-block align-baseline">
            <MentionChip mention={namedPerson(part.mention, names)} interactive={false} />
            <span className="sr-only">{mentionText(part.mention)}</span>
          </span>
        ),
      )}
    </>
  );
}
