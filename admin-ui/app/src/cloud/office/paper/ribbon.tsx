/* The bar above the page. Its tabs are the ones a word processor or a
 * presentation app puts there: Home for the words, Insert for what goes in,
 * Format for how it looks, View for the page itself. A button acts on the
 * selection and shows pressed for what the cursor is in; the Insert buttons
 * put a component in and select it, so its fields come up under the bar
 * (fields.tsx). */

import * as React from "react";
import type { EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { EmojiButton } from "@/emoji/emoji-button";
import { SLIDE_LAYOUTS } from "@/mdx/schema";
import {
  applyMark,
  clearFormatting,
  codeBlock,
  deleteSlide,
  duplicateSlide,
  indent,
  insertBlock,
  insertColumns,
  insertContainer,
  insertFootnote,
  insertNode,
  insertPageEdge,
  insertSlide,
  insertTable,
  insertTabs,
  listAt,
  markActive,
  marks,
  moveSlide,
  nodes,
  outdent,
  quoteActive,
  setSlideLayout,
  setStyle,
  slideIndexAt,
  styleAt,
  toggle,
  toggleList,
  toggleQuote,
  today,
  type ListKind,
  type MarkName,
} from "./commands";
import type { Command } from "prosemirror-state";
import type { Kind } from "./new";
import { insertFigureBox, insertList, insertRef } from "./figure-commands";
import { STEP } from "./sync";
import { ArrowDown, ArrowUp, Bold, Code, Copy, Delete, File, Highlighter, Italic, Keyboard, Link, List, ListChecks, ListIndentDecrease, ListIndentIncrease, ListOrdered, Maximize, Minimize, Play, Plus, Printer, Quote, Redo, Search, SquareCode, Strikethrough, Subscript, Superscript, Underline, Undo } from "@keyline-icons/react";

export type { Kind };
export type RibbonTab = "home" | "insert" | "format" | "view";

interface MarkTool {
  mark: MarkName;
  icon: IconComponent;
  label: MessageKey;
  keys?: string;
}

const MARKS: MarkTool[] = [
  { mark: "strong", icon: Bold, label: "office.tool.bold", keys: "Ctrl B" },
  { mark: "em", icon: Italic, label: "office.tool.italic", keys: "Ctrl I" },
  { mark: "underline", icon: Underline, label: "paper.underline", keys: "Ctrl U" },
  { mark: "strike", icon: Strikethrough, label: "office.tool.strikethrough", keys: "Ctrl Shift X" },
  { mark: "sub", icon: Subscript, label: "office.md.sub" },
  { mark: "sup", icon: Superscript, label: "office.md.sup" },
  { mark: "highlight", icon: Highlighter, label: "office.md.highlight", keys: "Ctrl Shift H" },
  { mark: "code", icon: Code, label: "office.md.code", keys: "Ctrl E" },
  { mark: "kbd", icon: Keyboard, label: "office.md.kbd" },
  { mark: "small", icon: Bold, label: "paper.small" },
];

const LISTS: { kind: ListKind; icon: IconComponent; label: MessageKey }[] = [
  { kind: "bullets", icon: List, label: "office.tool.bullets" },
  { kind: "numbers", icon: ListOrdered, label: "office.tool.numbering" },
  { kind: "tasks", icon: ListChecks, label: "office.md.tasks" },
];

const STYLES: ReadonlyArray<readonly [number, MessageKey]> = [
  [0, "office.style.normal"],
  [1, "office.style.heading1"],
  [2, "office.style.heading2"],
  [3, "office.style.heading3"],
  [4, "office.md.heading4"],
];

const TABS: ReadonlyArray<readonly [RibbonTab, MessageKey]> = [
  ["home", "paper.tab.home"],
  ["insert", "paper.tab.insert"],
  ["format", "paper.tab.format"],
  ["view", "paper.tab.view"],
];

type InsertItem = { id: string; label: MessageKey; run: () => void; slidesOnly?: boolean; paperOnly?: boolean; sep?: boolean };

export interface RibbonProps {
  view: EditorView | null;
  state: EditorState | null;
  kind: Kind;
  disabled: boolean;
  me: string;
  undo: () => void;
  redo: () => void;
  onPicture: () => void;
  onPageSetup: () => void;
  onPrint: () => void;
  onPresent: () => void;
  onFind: (replace?: boolean) => void;
  onShortcuts: () => void;
  tab: RibbonTab;
  onTab: (tab: RibbonTab) => void;
  zoom: number;
  onZoom: (zoom: number) => void;
  filmstrip: boolean;
  onFilmstrip: (show: boolean) => void;
  comments: boolean;
  onComments: (show: boolean) => void;
  layout: string | null;
}

export function Ribbon({
  view,
  state,
  kind,
  disabled,
  me,
  undo,
  redo,
  onPicture,
  onPageSetup,
  onPrint,
  onPresent,
  onFind,
  onShortcuts,
  tab,
  onTab,
  zoom,
  onZoom,
  filmstrip,
  onFilmstrip,
  comments,
  onComments,
  layout,
}: RibbonProps) {
  const t = useT();
  const off = disabled || view === null || state === null;
  const run = (cmd: Command) => {
    if (view === null) return;
    cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    view.focus();
  };
  const can = (cmd: Command) => state !== null && cmd(state);

  const icon = (key: string, label: string, image: IconComponent, onClick: () => void, pressed?: boolean, keys?: string, enabled = true) => (
    <Tooltip key={key}>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            aria-pressed={pressed}
            aria-keyshortcuts={keys?.replace(/ /g, "+").replace("Ctrl", "Control")}
            data-action={key}
            disabled={off || !enabled}
            className={cn("size-7", pressed && "bg-accent-wash text-accent hover:bg-accent-wash")}
            // Keep the page's selection: the button acts on it.
            onMouseDown={(e) => e.preventDefault()}
            onClick={onClick}
          />
        }
      >
        <KeylineIcon icon={image} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </TooltipTrigger>
      <TooltipContent side="bottom">
        {label}
        {keys !== undefined && <span className="ml-2 text-faint">{keys}</span>}
      </TooltipContent>
    </Tooltip>
  );

  const list = state === null ? null : listAt(state);
  const style = state === null ? 0 : styleAt(state);
  const slide = state === null ? -1 : slideIndexAt(state);
  const word = (key: MessageKey) => t(key);

  const inserts: InsertItem[] = [
    { id: "table", label: "paper.insert.table", run: () => run(insertTable()) },
    { id: "picture", label: "paper.insert.picture", run: onPicture },
    { id: "chart", label: "paper.insert.chart", run: () => run(insertBlock(nodes["chart"]!.create({ type: "bar", data: t("paper.chart.sample") }))) },
    { id: "equation", label: "paper.insert.equation", run: () => run(insertBlock(nodes["equation"]!.create({ tex: "", form: "dollar" }))) },
    { id: "math", label: "paper.insert.math", run: () => run(insertNode(nodes["math"]!.create({ tex: "", form: "dollar" }))) },
    { id: "rule", label: "paper.insert.rule", run: () => run(insertBlock(nodes["horizontal_rule"]!.create())), sep: true },
    { id: "callout", label: "paper.insert.callout", run: () => run(insertContainer("callout", { type: "note" })) },
    { id: "details", label: "paper.insert.details", run: () => run(insertContainer("details", { summary: word("paper.view.details") })) },
    { id: "columns", label: "paper.insert.columns", run: () => run(insertColumns()) },
    { id: "tabs", label: "paper.insert.tabs", run: () => run(insertTabs(t("paper.word.tab", { n: 1 }), t("paper.word.tab", { n: 2 }))) },
    { id: "codeBlock", label: "office.md.codeBlock", run: () => run(codeBlock), sep: true },
    { id: "figureBox", label: "paper.insert.figureBox", run: () => run(insertFigureBox(word("paper.view.caption"))) },
    { id: "ref", label: "paper.insert.ref", run: () => run(insertRef), sep: true },
    { id: "toc", label: "paper.insert.toc", run: () => run(insertBlock(nodes["toc"]!.create({ title: "" }))), paperOnly: true },
    { id: "lof", label: "paper.insert.lof", run: () => run(insertList("figure")), paperOnly: true },
    { id: "lot", label: "paper.insert.lot", run: () => run(insertList("table")), paperOnly: true },
    { id: "pageBreak", label: "paper.insert.pageBreak", run: () => run(insertBlock(nodes["page_break"]!.create())), paperOnly: true },
    { id: "header", label: "paper.insert.header", run: () => run(insertPageEdge("page_header")), paperOnly: true },
    {
      id: "footer",
      label: "paper.insert.footer",
      run: () => run(insertPageEdge("page_footer", [nodes["page_number"]!.create()])),
      paperOnly: true,
    },
    { id: "pageNumber", label: "paper.insert.pageNumber", run: () => run(insertNode(nodes["page_number"]!.create())), paperOnly: true, sep: true },
    { id: "footnote", label: "paper.insert.footnote", run: () => run(insertFootnote) },
    {
      id: "comment",
      label: "paper.insert.comment",
      run: () => run(applyMark(marks["comment"]!.create({ text: t("paper.comment.new"), author: me, date: today() }), t("paper.insert.comment"))),
    },
    { id: "mention", label: "paper.insert.mention", run: () => run(insertNode(nodes["mention"]!.create({ login: me }))) },
    { id: "date", label: "paper.insert.date", run: () => run(insertNode(nodes["date"]!.create({ value: today(), format: "long" }))) },
    { id: "embed", label: "paper.insert.embed", run: () => run(insertNode(nodes["embed"]!.create({ href: "https://", title: "" }))) },
    { id: "notes", label: "paper.insert.notes", run: () => run(insertContainer("notes")), slidesOnly: true },
  ];

  const styleSelect = (testid?: string) => (
    <NativeSelect
      aria-label={t("office.tool.style")}
      className="w-36 [&_select]:h-8"
      value={String(style)}
      disabled={off}
      data-testid={testid}
      onChange={(e) => run(setStyle(Number(e.target.value)))}
    >
      {STYLES.map(([level, key]) => (
        <NativeSelectOption key={level} value={String(level)}>
          {t(key)}
        </NativeSelectOption>
      ))}
    </NativeSelect>
  );

  const markButtons = MARKS.map((m) =>
    icon(m.mark, t(m.label), m.icon, () => run(toggle(m.mark)), state !== null && markActive(state, m.mark), m.keys, can(toggle(m.mark))),
  );
  const listButtons = LISTS.map((l) => icon(l.kind, t(l.label), l.icon, () => run(toggleList(l.kind)), list === l.kind, undefined, can(toggleList(l.kind))));

  // An emoji goes in as text where the cursor is, like a typed letter.
  const emoji = (
    <EmojiButton
      key="emoji"
      side="bottom"
      disabled={off}
      className="size-7"
      onPick={(picked) => view?.dispatch(view.state.tr.insertText(picked).scrollIntoView().setMeta(STEP, true))}
      returnFocus={() => view?.focus()}
    />
  );

  const home = (
    <>
      {icon("undo", t("office.tool.undo"), Undo, undo, undefined, "Ctrl Z")}
      {icon("redo", t("office.tool.redo"), Redo, redo, undefined, "Ctrl Y")}
      <Rule />
      {icon("find", t("paper.find.title"), Search, () => onFind(), undefined, "Ctrl F")}
      <Rule />
      {kind === "slides" && (
        <>
          <Button variant="ghost" size="sm" disabled={off} onMouseDown={(e) => e.preventDefault()} onClick={() => run(insertSlide())} data-action="slide">
            <KeylineIcon icon={Plus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("office.tool.newSlide")}
          </Button>
          <Rule />
        </>
      )}
      {styleSelect("paper-style")}
      <Rule />
      {markButtons.slice(0, 9)}
      {icon(
        "link",
        t("office.tool.link"),
        Link,
        () => run(applyMark(marks["link"]!.create({ href: "https://" }), "https://")),
        state !== null && markActive(state, "link"),
        "Ctrl K",
      )}
      <Rule />
      {listButtons}
      {icon("outdent", t("paper.outdent"), ListIndentDecrease, () => run(outdent), undefined, "Shift Tab", can(outdent))}
      {icon("indent", t("paper.indent"), ListIndentIncrease, () => run(indent), undefined, "Tab", can(indent))}
      {icon("quote", t("office.md.quote"), Quote, () => run(toggleQuote), state !== null && quoteActive(state))}
      {icon("codeBlock", t("office.md.codeBlock"), SquareCode, () => run(codeBlock), state?.selection.$from.parent.type === nodes["code_block"])}
      {emoji}
      <Rule />
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<Button variant="ghost" size="sm" disabled={off} data-testid="paper-insert" onMouseDown={(e) => e.preventDefault()} />}
        >
          <KeylineIcon icon={Plus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("paper.insert")}
          <KeylineIcon icon={ArrowDown} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent
          className="max-h-[70dvh] overflow-y-auto"
          // An insert puts the cursor in the page; closing the menu must not
          // take it back to this button, or the next keys press it.
          finalFocus={(type) => {
            const a = document.activeElement;
            if (a !== null && a !== document.body && a.closest("[data-slot=dropdown-menu-content]") === null) return false;
            return type === "keyboard" || view === null ? true : view.dom;
          }}
        >
          {inserts
            .filter((i) => !(i.slidesOnly && kind !== "slides") && !(i.paperOnly && kind !== "paper"))
            .map((i) => (
              <React.Fragment key={i.id}>
                <DropdownMenuItem data-insert={i.id} onClick={i.run}>
                  {t(i.label)}
                </DropdownMenuItem>
                {i.sep && <DropdownMenuSeparator />}
              </React.Fragment>
            ))}
        </DropdownMenuContent>
      </DropdownMenu>
      {kind === "paper" && (
        <Button variant="ghost" size="sm" disabled={off} onClick={onPageSetup} data-action="pageSetup">
          <KeylineIcon icon={File} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span className="max-md:sr-only">{t("paper.pageSetup")}</span>
        </Button>
      )}
    </>
  );

  const insertTab = [emoji, <Rule key="emoji-rule" />].concat(inserts
    .filter((i) => !(i.slidesOnly && kind !== "slides") && !(i.paperOnly && kind !== "paper"))
    .map((i) => (
      <React.Fragment key={i.id}>
        <Button variant="ghost" size="sm" disabled={off} data-insert={i.id} onMouseDown={(e) => e.preventDefault()} onClick={i.run}>
          {t(i.label)}
        </Button>
        {i.sep && <Rule />}
      </React.Fragment>
    )));

  const format = (
    <>
      {styleSelect()}
      <Rule />
      {markButtons}
      {icon("clearFormatting", t("paper.format.clear"), Delete, () => run(clearFormatting), undefined, undefined, !state || !state.selection.empty)}
      <Rule />
      {listButtons}
      {icon("outdent", t("paper.outdent"), ListIndentDecrease, () => run(outdent), undefined, "Shift Tab", can(outdent))}
      {icon("indent", t("paper.indent"), ListIndentIncrease, () => run(indent), undefined, "Tab", can(indent))}
      {icon("quote", t("office.md.quote"), Quote, () => run(toggleQuote), state !== null && quoteActive(state))}
      {icon("codeBlock", t("office.md.codeBlock"), SquareCode, () => run(codeBlock), state?.selection.$from.parent.type === nodes["code_block"])}
      <Rule />
      {kind === "slides" ? (
        <NativeSelect
          aria-label={t("paper.field.layout")}
          className="w-36 [&_select]:h-8"
          value={layout ?? "content"}
          disabled={off}
          data-testid="paper-layout"
          onChange={(e) => run(setSlideLayout(e.target.value))}
        >
          {SLIDE_LAYOUTS.map((value) => (
            <NativeSelectOption key={value} value={value}>
              {t(`paper.layout.${value}` as MessageKey)}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      ) : (
        <Button variant="ghost" size="sm" disabled={off} onClick={onPageSetup} data-action="pageSetup">
          <KeylineIcon icon={File} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span className="max-md:sr-only">{t("paper.pageSetup")}</span>
        </Button>
      )}
      {kind === "slides" && (
        <>
          <Rule />
          <Button variant="ghost" size="sm" disabled={off || !can(duplicateSlide(slide))} onMouseDown={(e) => e.preventDefault()} onClick={() => view !== null && run(duplicateSlide(slide))} data-action="duplicateSlide">
            <KeylineIcon icon={Copy} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("paper.slide.duplicate")}
          </Button>
          <Button variant="ghost" size="sm" disabled={off || !can(deleteSlide(slide))} onMouseDown={(e) => e.preventDefault()} onClick={() => view !== null && run(deleteSlide(slide))} data-action="deleteSlide">
            <KeylineIcon icon={Delete} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("paper.slide.delete")}
          </Button>
          {icon("moveSlideUp", t("paper.slide.moveUp"), ArrowUp, () => view !== null && run(moveSlide(slide, -1)), undefined, undefined, can(moveSlide(slide, -1)))}
          {icon("moveSlideDown", t("paper.slide.moveDown"), ArrowDown, () => view !== null && run(moveSlide(slide, 1)), undefined, undefined, can(moveSlide(slide, 1)))}
        </>
      )}
    </>
  );

  const viewTab = (
    <>
      {icon("zoomOut", t("office.zoomOut"), Minimize, () => onZoom(Math.max(0.5, Math.round((zoom - 0.1) * 10) / 10)), undefined, undefined, zoom > 0.5)}
      <span className="min-w-12 text-center text-[13px] tabular-nums" data-testid="paper-zoom-value">
        {Math.round(zoom * 100)}%
      </span>
      {icon("zoomIn", t("office.zoomIn"), Maximize, () => onZoom(Math.min(2, Math.round((zoom + 0.1) * 10) / 10)), undefined, undefined, zoom < 2)}
      <Button variant="ghost" size="sm" onClick={() => onZoom(1)} data-action="fit">
        100%
      </Button>
      <Rule />
      {icon("find", t("paper.find.title"), Search, () => onFind(), undefined, "Ctrl F")}
      {icon("findReplace", t("paper.find.replaceTitle"), Search, () => onFind(true), undefined, "Ctrl H")}
      {icon("shortcuts", t("paper.shortcuts"), Keyboard, onShortcuts, undefined, "Ctrl /")}
      {kind === "slides" && (
        <Button
          variant="ghost"
          size="sm"
          aria-pressed={filmstrip}
          onClick={() => onFilmstrip(!filmstrip)}
          data-action="filmstrip"
          className={cn(filmstrip && "bg-accent-wash text-accent")}
        >
          {t("paper.view.filmstrip")}
        </Button>
      )}
      <Button
        variant="ghost"
        size="sm"
        aria-pressed={comments}
        onClick={() => onComments(!comments)}
        data-action="comments"
        className={cn(comments && "bg-accent-wash text-accent")}
      >
        {t("paper.comments")}
      </Button>
      <Rule />
      <Button variant="ghost" size="sm" onClick={onPrint} data-action="printRibbon">
        <KeylineIcon icon={Printer} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("paper.print")}
      </Button>
      {kind === "slides" && (
        <Button variant="ghost" size="sm" onClick={onPresent} data-action="presentRibbon">
          <KeylineIcon icon={Play} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("office.tool.present")}
        </Button>
      )}
    </>
  );

  return (
    <div className="paper-ribbon">
      <div className="paper-ribbon-tabs" role="tablist" aria-label={t("paper.ribbon.tabs")}>
        {TABS.map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            data-tab={id}
            className="paper-ribbon-tab"
            onClick={() => onTab(id)}
          >
            {t(label)}
          </button>
        ))}
      </div>
      <div
        role="toolbar"
        aria-label={t("office.toolbar")}
        className="flex min-h-11 shrink-0 flex-wrap items-center gap-x-0.5 gap-y-1 border-b border-hair bg-surface px-2 py-1.5 sm:px-3"
        data-testid="paper-toolbar"
      >
        {tab === "home" && home}
        {tab === "insert" && insertTab}
        {tab === "format" && format}
        {tab === "view" && viewTab}
      </div>
    </div>
  );
}

function Rule() {
  return <span aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-line" />;
}
