/* The shortcut sheet, opened with Ctrl / from the page or the View tab.
 * Every row names a key and the action it does in this editor. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Kbd } from "@/components/ui/kbd";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

export type Row = readonly [MessageKey, string];
export type Group = readonly [MessageKey, Row[]];

const GROUPS: ReadonlyArray<Group> = [
  [
    "paper.keys.general",
    [
      ["office.tool.undo", "Ctrl Z"],
      ["office.tool.redo", "Ctrl Y"],
      ["paper.find.title", "Ctrl F"],
      ["paper.find.replaceTitle", "Ctrl H"],
      ["paper.shortcuts", "Ctrl /"],
      ["office.tool.link", "Ctrl K"],
      ["paper.print", "Ctrl P"],
    ],
  ],
  [
    "paper.keys.format",
    [
      ["office.tool.bold", "Ctrl B"],
      ["office.tool.italic", "Ctrl I"],
      ["paper.underline", "Ctrl U"],
      ["office.tool.strikethrough", "Ctrl Shift X"],
      ["office.md.highlight", "Ctrl Shift H"],
      ["office.md.code", "Ctrl E"],
      ["office.style.normal", "Ctrl 0"],
      ["office.style.heading1", "Ctrl Alt 1"],
      ["office.style.heading2", "Ctrl Alt 2"],
      ["office.style.heading3", "Ctrl Alt 3"],
      ["office.md.heading4", "Ctrl Alt 4"],
      ["office.tool.bullets", "Ctrl Shift 8"],
      ["office.tool.numbering", "Ctrl Shift 7"],
      ["office.md.tasks", "Ctrl Shift 9"],
      ["paper.indent", "Tab"],
      ["paper.outdent", "Shift Tab"],
      ["paper.insert.pageBreak", "Ctrl Enter"],
      ["paper.format.clear", "Ctrl Shift \\"],
    ],
  ],
  [
    "paper.slides",
    [
      ["office.tool.newSlide", "Ctrl M"],
      ["paper.slide.duplicate", "Ctrl Shift D"],
      ["paper.slide.delete", "Ctrl Shift Backspace"],
      ["paper.slide.moveUp", "Ctrl Shift Up"],
      ["paper.slide.moveDown", "Ctrl Shift Down"],
      ["office.tool.present", "F"],
      ["present.keys.notes", "N"],
      ["present.keys.split", "P"],
    ],
  ],
];

export function ShortcutsDialog({
  open,
  onOpenChange,
  groups = GROUPS,
  testId = "paper-shortcuts",
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The rows to show; the paper editor's own sheet when left out. */
  groups?: ReadonlyArray<Group>;
  testId?: string;
}) {
  const t = useT();
  const id = React.useId();
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={`${id}-title`} data-testid={testId}>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("paper.shortcuts")}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        {groups.map(([group, rows]) => (
          <section key={group} className="flex flex-col gap-1">
            <h3 className="text-[12px] font-semibold text-ink">{t(group)}</h3>
            {rows.map(([label, keys]) => (
              <div key={label} className="flex items-center justify-between gap-4 text-[13px]">
                <span>{t(label)}</span>
                <Kbd className="px-2 text-[12px]">{keys}</Kbd>
              </div>
            ))}
          </section>
        ))}
      </DialogBody>
      <DialogFooter>
        <Button variant="secondary" onClick={() => onOpenChange(false)}>
          {t("cloud.close")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
