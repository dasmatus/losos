/* Everything the strip above the page can do, as data. The strip
 * (strip.tsx) draws the groups as buttons; the command palette lists the
 * same actions while a document is open (palette/app-actions.ts), so each
 * one is written once. */

import type { Command, EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import type { IconComponent } from "@/lib/icon";
import type { MessageKey } from "@/lib/i18n";
import {
  applyMark,
  clearFormatting,
  codeBlock,
  deleteSlide,
  duplicateSlide,
  indent,
  insertSlide,
  listAt,
  markActive,
  marks,
  moveSlide,
  nodes,
  outdent,
  quoteActive,
  slideIndexAt,
  toggle,
  toggleList,
  toggleQuote,
  type ListKind,
  type MarkName,
} from "./commands";
import type { Kind } from "./new";
import { STEP } from "./sync";
import { ArrowDown, ArrowUp, Bold, CaseSensitive, Code, Copy, Delete, FilePlus, Highlighter, Italic, Keyboard, Link, List, ListChecks, ListIndentDecrease, ListIndentIncrease, ListOrdered, MessageSquare, PanelLeft, Plus, Quote, Redo, Search, SquareCode, Strikethrough, Subscript, Superscript, Underline, Undo } from "@keyline-icons/react";

export interface StripAction {
  id: string;
  label: string;
  icon: IconComponent;
  /** The keys that do the same, written "Ctrl B". */
  keys?: string;
  pressed?: boolean;
  enabled?: boolean;
  /** Not for this kind of document. */
  hidden?: boolean;
  /** Only in the palette: the slide strip's menu and the find bar have it. */
  paletteOnly?: boolean;
  run: () => void;
}

export interface StripContext {
  view: EditorView | null;
  state: EditorState | null;
  kind: Kind;
  t: (key: MessageKey) => string;
  undo: () => void;
  redo: () => void;
  onFind: (replace?: boolean) => void;
  onShortcuts: () => void;
  filmstrip: boolean;
  onFilmstrip: (show: boolean) => void;
  comments: boolean;
  onComments: (show: boolean) => void;
  /** Starts a new document from the open template; null on anything else. */
  onFromTemplate: (() => void) | null;
}

const MARKS: ReadonlyArray<readonly [MarkName, IconComponent, MessageKey, string?]> = [
  ["strong", Bold, "office.tool.bold", "Ctrl B"],
  ["em", Italic, "office.tool.italic", "Ctrl I"],
  ["underline", Underline, "paper.underline", "Ctrl U"],
  ["strike", Strikethrough, "office.tool.strikethrough", "Ctrl Shift X"],
  ["sub", Subscript, "office.md.sub"],
  ["sup", Superscript, "office.md.sup"],
  ["highlight", Highlighter, "office.md.highlight", "Ctrl Shift H"],
  ["code", Code, "office.md.code", "Ctrl E"],
  ["kbd", Keyboard, "office.md.kbd"],
  ["small", CaseSensitive, "paper.small"],
];

const LISTS: ReadonlyArray<readonly [ListKind, IconComponent, MessageKey]> = [
  ["bullets", List, "office.tool.bullets"],
  ["numbers", ListOrdered, "office.tool.numbering"],
  ["tasks", ListChecks, "office.md.tasks"],
];

/** The strip's groups, in the order they are drawn, a rule between each. */
export function stripGroups(c: StripContext): StripAction[][] {
  const { state, view, t } = c;
  const run = (cmd: Command) => {
    if (view === null) return;
    cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    view.focus();
  };
  const can = (cmd: Command) => state !== null && cmd(state);
  const list = state === null ? null : listAt(state);
  const slide = state === null ? -1 : slideIndexAt(state);
  const slides = c.kind !== "slides";

  const history: StripAction[] = [
    { id: "undo", label: t("office.tool.undo"), icon: Undo, keys: "Ctrl Z", run: c.undo },
    { id: "redo", label: t("office.tool.redo"), icon: Redo, keys: "Ctrl Y", run: c.redo },
    { id: "find", label: t("paper.find.title"), icon: Search, keys: "Ctrl F", run: () => c.onFind() },
    { id: "findReplace", label: t("paper.find.replaceTitle"), icon: Search, keys: "Ctrl H", paletteOnly: true, run: () => c.onFind(true) },
  ];
  const text: StripAction[] = [
    ...MARKS.map(([mark, icon, label, keys]): StripAction => ({
      id: mark,
      label: t(label),
      icon,
      ...(keys === undefined ? {} : { keys }),
      pressed: state !== null && markActive(state, mark),
      enabled: can(toggle(mark)),
      run: () => run(toggle(mark)),
    })),
    {
      id: "link",
      label: t("office.tool.link"),
      icon: Link,
      keys: "Ctrl K",
      pressed: state !== null && markActive(state, "link"),
      run: () => run(applyMark(marks["link"]!.create({ href: "https://" }), "https://")),
    },
    { id: "clearFormatting", label: t("paper.format.clear"), icon: Delete, enabled: state !== null && !state.selection.empty, run: () => run(clearFormatting) },
  ];
  const blocks: StripAction[] = [
    ...LISTS.map(([kind, icon, label]): StripAction => ({
      id: kind,
      label: t(label),
      icon,
      pressed: list === kind,
      enabled: can(toggleList(kind)),
      run: () => run(toggleList(kind)),
    })),
    { id: "outdent", label: t("paper.outdent"), icon: ListIndentDecrease, keys: "Shift Tab", enabled: can(outdent), run: () => run(outdent) },
    { id: "indent", label: t("paper.indent"), icon: ListIndentIncrease, keys: "Tab", enabled: can(indent), run: () => run(indent) },
    { id: "quote", label: t("office.md.quote"), icon: Quote, pressed: state !== null && quoteActive(state), run: () => run(toggleQuote) },
    {
      id: "codeBlock",
      label: t("office.md.codeBlock"),
      icon: SquareCode,
      pressed: state?.selection.$from.parent.type === nodes["code_block"],
      run: () => run(codeBlock),
    },
  ];
  const deck: StripAction[] = [
    { id: "slide", label: t("office.tool.newSlide"), icon: Plus, hidden: slides, run: () => run(insertSlide()) },
    { id: "duplicateSlide", label: t("paper.slide.duplicate"), icon: Copy, hidden: slides, paletteOnly: true, enabled: can(duplicateSlide(slide)), run: () => run(duplicateSlide(slide)) },
    { id: "deleteSlide", label: t("paper.slide.delete"), icon: Delete, hidden: slides, paletteOnly: true, enabled: can(deleteSlide(slide)), run: () => run(deleteSlide(slide)) },
    { id: "moveSlideUp", label: t("paper.slide.moveUp"), icon: ArrowUp, hidden: slides, paletteOnly: true, enabled: can(moveSlide(slide, -1)), run: () => run(moveSlide(slide, -1)) },
    { id: "moveSlideDown", label: t("paper.slide.moveDown"), icon: ArrowDown, hidden: slides, paletteOnly: true, enabled: can(moveSlide(slide, 1)), run: () => run(moveSlide(slide, 1)) },
  ];
  const panes: StripAction[] = [
    { id: "filmstrip", label: t("paper.view.filmstrip"), icon: PanelLeft, hidden: slides, pressed: c.filmstrip, run: () => c.onFilmstrip(!c.filmstrip) },
    { id: "comments", label: t("paper.comments"), icon: MessageSquare, pressed: c.comments, run: () => c.onComments(!c.comments) },
    { id: "fromTemplate", label: t("paper.fromThisTemplate"), icon: FilePlus, hidden: c.onFromTemplate === null, run: () => c.onFromTemplate?.() },
    { id: "shortcuts", label: t("paper.shortcuts"), icon: Keyboard, keys: "Ctrl /", paletteOnly: true, run: c.onShortcuts },
  ];
  return [history, deck, text, blocks, panes];
}
