/* Where a formula is written: a cell of a column of formulas, and the bar
 * over the grid. Both suggest the sheet's columns and the functions. */

import * as React from "react";
import { flushSync } from "react-dom";
import { CodeLineSoon, expectCodeLine } from "@/components/code-line-soon";
import type { Helper } from "@/components/editor/helper";
import { sheetHelp } from "@/lib/formula-help/language";
import { cn } from "@/lib/utils";
import type { Field } from "./types";

/** Kept while the columns and the last row stay the same. */
export function useSheetHelp(fields: readonly Field[], last: number): Helper {
  const columns = JSON.stringify(fields.map(({ name, kind }) => ({ name, formulas: kind === "formula" || kind === "any", text: kind === "text" || kind === "mdx" })));
  const formulas = fields.some(({ kind }) => kind === "formula" || kind === "any");
  React.useEffect(() => {
    if (formulas) expectCodeLine();
  }, [formulas]);
  return React.useMemo(() => sheetHelp(JSON.parse(columns), last), [columns, last]);
}

/** The frame is the grid's or the bar's own. */
const bare = "rounded-none border-0 bg-transparent text-[13px] focus-within:ring-0 focus-visible:ring-0";

/** Runs one of the two ends of writing, once: a box taken away while it has
 *  the cursor may say again that it was left. */
function useOnce(): (then: () => void) => void {
  const done = React.useRef(false);
  return (then) => {
    if (done.current) return;
    done.current = true;
    then();
  };
}

export interface FormulaCellProps {
  helper: Helper;
  label: string;
  /** The look of the cell's text. */
  className?: string;
  /** Somebody has just begun the formula, so it opens with the cursor in it. */
  writing?: boolean;
  /** What the cell shows while nobody writes in it. */
  shown: string;
  /** The formula as it is written so far. */
  value: string;
  onDraft: (value: string) => void;
  onOpen: () => void;
  /** Also before a move and on leaving the cell. The text comes along: a
   *  key may arrive before the page has drawn the last draft. */
  onSave: (value: string) => void;
  /** Down after Enter, sideways after Tab. */
  onMove: (rows: number, columns: number) => void;
  onCancel: () => void;
}

/** Shows the result, and the formula once the cursor is in it. */
export function FormulaCell(props: FormulaCellProps) {
  const [open, setOpen] = React.useState(props.writing === true);
  if (open) return <OpenCell {...props} onClose={() => setOpen(false)} />;
  const start = () => {
    props.onOpen();
    setOpen(true);
  };
  return <input readOnly className={cn("block h-[35px] w-full px-2 text-[13px] outline-none", props.className, "bg-transparent")} aria-label={props.label} value={props.shown} onFocus={start} />;
}

function OpenCell({ helper, label, value, onDraft, onSave, onMove, onCancel, onClose }: FormulaCellProps & { onClose: () => void }) {
  const once = useOnce();
  const text = React.useRef(value);
  const end = (then: () => void) => once(() => {
    then();
    onClose();
  });
  const save = (move?: () => void) => end(() => {
    onSave(text.current);
    move?.();
  });
  /** Drawn before the next key: React takes its time over an event from a
   *  shadow root, and the grid would take that key for the closed cell's. */
  const now = (leave: () => void) => flushSync(leave);
  // The grid puts what is pasted into its cells, and this text is not one.
  const keep = (event: React.ClipboardEvent) => event.stopPropagation();
  return (
    <div className="h-[35px] w-full min-w-56 bg-surface" onCopy={keep} onCut={keep} onPaste={keep}>
      <CodeLineSoon
        autoFocus
        helper={helper}
        label={label}
        className={cn(bare, "[--code-line-inset:8px]")}
        value={value}
        onChange={(next) => {
          text.current = next;
          onDraft(next);
        }}
        onEnter={() => now(() => save(() => onMove(1, 0)))}
        onTab={(back) => now(() => save(() => onMove(0, back ? -1 : 1)))}
        onEscape={() => now(() => end(onCancel))}
        onBlur={() => save()}
      />
    </div>
  );
}

export interface FormulaBarProps {
  helper: Helper;
  label: string;
  value: string;
  /** Somebody has just begun the formula here. */
  writing: boolean;
  onDraft: (value: string) => void;
  onSave: (value: string) => void;
  onCancel: () => void;
}

/** The bar over a cell of formulas. */
export function FormulaBar({ helper, label, value, writing, onDraft, onSave, onCancel }: FormulaBarProps) {
  /** Written since the bar was entered; null is nothing, or given up. */
  const text = React.useRef<string | null>(writing ? value : null);
  return (
    <CodeLineSoon
      autoFocus={writing}
      helper={helper}
      label={label}
      placeholder={label}
      className={cn(bare, "h-full min-w-0 flex-1 [--code-line-inset:4px]")}
      value={value}
      onChange={(next) => {
        text.current = next;
        onDraft(next);
      }}
      onEnter={(leave) => leave()}
      onEscape={(leave) => {
        text.current = null;
        onCancel();
        leave();
      }}
      onBlur={() => {
        if (text.current !== null) onSave(text.current);
        text.current = null;
      }}
    />
  );
}
