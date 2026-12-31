/* The inside of a cell: a box to write in close to the chosen cell, and the
 * same text at the same place, with no box, everywhere else. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import type { Helper } from "@/components/editor/helper";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { displayed, isFormula, show } from "./cells";
import { FormulaCell } from "./formula-line";
import type { GridActions } from "./grid-actions";
import { styleClasses } from "./looks";
import { MdxCell } from "./mdx-cell";
import type { CellData, CellRef, Field } from "./types";

export interface CellBoxProps {
  field: Field;
  row: number;
  data: CellData | undefined;
  /** Close to the chosen cell: drawn with everything it needs to write. */
  near: boolean;
  /** The cell the keyboard writes to. */
  chosen: boolean;
  draft: string | undefined;
  /** The MDX being written in this cell. */
  source: string | undefined;
  helper: Helper;
  actions: GridActions;
  onDrawn: () => void;
}

/** The text of a cell has one place, whatever draws it. */
const line = "block h-[35px] w-full bg-transparent px-2 text-[13px] leading-[35px]";

export function CellBox(props: CellBoxProps) {
  return props.field.kind === "mdx" ? <MdxBox {...props} /> : <PlainBox {...props} />;
}

function PlainBox(props: CellBoxProps) {
  const { field, row, data, draft, near } = props;
  // Once a formula is begun its editor stays until it is saved or given up,
  // also while the "=" is gone again.
  const [begun, setBegun] = React.useState(false);
  /** Begun in this very box, not in the bar over the grid. */
  const [here, setHere] = React.useState(false);
  const raw = show(data?.raw);
  const shown = draft ?? displayed(data?.value ?? data?.raw, data?.style?.numberFormat);
  const formula = isFormula(field, draft ?? raw) || (begun && draft !== undefined);
  if (formula !== begun) {
    setBegun(formula);
    if (!formula) setHere(false);
  }
  if (!near) return shown === "" ? null : <span className={cn(line, "overflow-hidden whitespace-pre", styleClasses(data?.style), "bg-transparent")}>{shown}</span>;
  if (formula) {
    const { helper, actions } = props;
    const ref = { row, fieldId: field.id };
    return (
      <FormulaCell
        key="formula"
        writing={here}
        helper={helper}
        label={`${field.name} ${row}`}
        className={styleClasses(data?.style)}
        shown={shown}
        value={draft ?? raw}
        onDraft={(value) => actions.draft(ref, value)}
        onOpen={() => actions.open(ref)}
        onSave={(value) => actions.leave(field, row, value)}
        onMove={actions.move}
        onCancel={actions.cancel}
      />
    );
  }
  return <TextBox {...props} raw={raw} shown={shown} onBegin={() => setHere(true)} />;
}

function TextBox({ field, row, data, draft, raw, shown, actions, onBegin }: CellBoxProps & { raw: string; shown: string; onBegin: () => void }) {
  const [open, setOpen] = React.useState(false);
  /** The editor for formulas is taking this box's place. */
  const giving = React.useRef(false);
  const ref: CellRef = { row, fieldId: field.id };
  return (
    <input
      data-cell-input={`${row}:${field.id}`}
      className={cn(line, "outline-none", styleClasses(data?.style), "bg-transparent")}
      aria-label={`${field.name} ${row}`}
      // The number as it is kept, not as it is shown, is what one edits.
      value={open ? (draft ?? raw) : shown}
      onChange={(event) => {
        giving.current = field.kind === "any" && event.target.value.startsWith("=");
        if (giving.current) onBegin();
        actions.draft(ref, event.target.value);
      }}
      onFocus={() => {
        setOpen(true);
        actions.open(ref);
      }}
      onBlur={() => {
        setOpen(false);
        if (!giving.current) actions.leave(field, row, draft);
      }}
      onKeyDown={(event) => {
        if (event.key === "Enter" || event.key === "Tab") {
          event.preventDefault();
          const back = event.shiftKey ? -1 : 1;
          actions.next(field, row, event.currentTarget.value, event.key === "Enter" ? back : 0, event.key === "Tab" ? back : 0);
        } else if (event.key === "Escape") {
          event.preventDefault();
          actions.cancel();
        }
      }}
    />
  );
}

function MdxBox({ field, row, data, chosen, source, actions, onDrawn }: CellBoxProps) {
  const t = useT();
  const raw = show(data?.raw);
  const ref: CellRef = { row, fieldId: field.id };
  if (source !== undefined) {
    return (
      <textarea
        data-tall={`${row}:${field.id}`}
        className="block h-24 w-full resize-none bg-surface p-2 font-mono text-[12px] outline-none"
        aria-label={`${field.name} ${row} MDX`}
        value={source}
        onChange={(event) => actions.mdx(ref, event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== "Escape") return;
          event.preventDefault();
          actions.mdx(ref, null);
        }}
      />
    );
  }
  if (raw === "" && !chosen) return null;
  return (
    <div data-tall={`${row}:${field.id}`} className={cn("px-2 py-1", raw === "" && "py-0.5")}>
      {raw !== "" && <MdxCell source={raw} onDrawn={onDrawn} />}
      <Button variant="link" size="inline" className="text-[11px]" onClick={() => actions.mdx(ref, raw)}>
        {t("sheets.editMdx")}
      </Button>
    </div>
  );
}
