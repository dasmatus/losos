/* The Markdown editor's shortcut sheet, opened with Ctrl /. Reuses the
 * paper editor's dialog; these are the keys the Markdown keymap binds. */

import type { Group } from "../paper/shortcuts";

export const MD_GROUPS: ReadonlyArray<Group> = [
  [
    "paper.keys.general",
    [
      ["office.tool.undo", "Ctrl Z"],
      ["office.tool.redo", "Ctrl Y / Ctrl Shift Z"],
      ["paper.shortcuts", "Ctrl /"],
      ["office.tool.link", "Ctrl K"],
    ],
  ],
  [
    "paper.keys.format",
    [
      ["office.tool.bold", "Ctrl B"],
      ["office.tool.italic", "Ctrl I"],
      ["office.tool.strikethrough", "Ctrl Shift X"],
      ["office.md.highlight", "Ctrl Shift H"],
      ["office.md.code", "Ctrl E"],
      ["office.style.normal", "Ctrl 0"],
      ["office.style.heading1", "Ctrl Alt 1"],
      ["office.style.heading2", "Ctrl Alt 2"],
      ["office.style.heading3", "Ctrl Alt 3"],
      ["office.md.heading4", "Ctrl Alt 4"],
      ["office.md.heading5", "Ctrl Alt 5"],
      ["office.md.heading6", "Ctrl Alt 6"],
      ["office.tool.bullets", "Ctrl Shift 8"],
      ["office.tool.numbering", "Ctrl Shift 7"],
      ["office.md.tasks", "Ctrl Shift 9"],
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
