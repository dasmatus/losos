/* Obsidian-style live preview for Markdown in CodeMirror. */

import {
  cursorLineBoundaryBackward,
  cursorLineBoundaryForward,
  defaultKeymap,
  selectLineBoundaryBackward,
  selectLineBoundaryForward,
} from "@codemirror/commands";
import { markdown, markdownLanguage, deleteMarkupBackward, insertNewlineContinueMarkup } from "@codemirror/lang-markdown";
import { syntaxTree } from "@codemirror/language";
import { EditorSelection, StateEffect, StateField, type Extension, type Range, type RangeSet } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, WidgetType, type DecorationSet, type KeyBinding, type ViewUpdate } from "@codemirror/view";
import { mentionSegments, type Mention } from "@/lib/mentions";

export interface LiveMarkdownOptions {
  names?: ReadonlyMap<string, string>;
}

interface DocRange {
  from: number;
  to: number;
}

const EMPTY_NAMES: ReadonlyMap<string, string> = new Map();

export const setMentionNamesEffect = StateEffect.define<ReadonlyMap<string, string>>();

export const mentionNamesState = StateField.define<ReadonlyMap<string, string>>({
  create: () => EMPTY_NAMES,
  update(value, transaction) {
    let next = value;
    for (const effect of transaction.effects) {
      if (effect.is(setMentionNamesEffect)) next = effect.value;
    }
    return next;
  },
});

export function setMentionNames(view: EditorView, names: ReadonlyMap<string, string>): void {
  view.dispatch({ effects: setMentionNamesEffect.of(names) });
}

class BulletWidget extends WidgetType {
  override eq(): boolean {
    return true;
  }

  override toDOM(): HTMLElement {
    const span = document.createElement("span");
    span.className = "cm-md-list";
    span.textContent = "•";
    return span;
  }
}

const bulletWidget = new BulletWidget();

class CheckboxWidget extends WidgetType {
  constructor(
    readonly pos: number,
    readonly checked: boolean,
  ) {
    super();
  }

  override eq(other: WidgetType): boolean {
    return other instanceof CheckboxWidget && other.pos === this.pos && other.checked === this.checked;
  }

  override toDOM(view: EditorView): HTMLElement {
    const span = document.createElement("span");
    span.className = "cm-md-task";
    span.setAttribute("role", "checkbox");
    span.setAttribute("aria-checked", this.checked ? "true" : "false");
    span.addEventListener("mousedown", (event) => {
      event.preventDefault();
      event.stopPropagation();
      const raw = view.state.doc.sliceString(this.pos, this.pos + 3);
      if (!/^\[(?:x|X| )\]$/.test(raw)) return;
      const checked = raw.charAt(1).toLowerCase() === "x";
      view.dispatch({
        changes: { from: this.pos + 1, to: this.pos + 2, insert: checked ? " " : "x" },
        userEvent: "input",
      });
    });
    return span;
  }
}

class MentionWidget extends WidgetType {
  constructor(
    readonly raw: string,
    readonly label: string,
  ) {
    super();
  }

  override eq(other: WidgetType): boolean {
    return other instanceof MentionWidget && other.raw === this.raw && other.label === this.label;
  }

  override toDOM(): HTMLElement {
    const span = document.createElement("span");
    span.className = "cm-md-mention";
    span.setAttribute("data-mention-raw", this.raw);
    span.textContent = this.label;
    return span;
  }
}

function mentionDisplay(mention: Mention, names: ReadonlyMap<string, string>): string {
  if (mention.kind !== "person") return mention.label;
  let name = mention.label.replace(/^@/, "");
  if (mention.matrixId !== undefined && names.has(mention.matrixId)) name = names.get(mention.matrixId) ?? name;
  return `@${name.replace(/^@/, "")}`;
}

function touches(view: EditorView, from: number, to: number): boolean {
  if (!view.hasFocus) return false;
  return view.state.selection.ranges.some((range) => range.from <= to && range.to >= from);
}

function touchesLine(view: EditorView, pos: number): boolean {
  if (!view.hasFocus) return false;
  const line = view.state.doc.lineAt(pos);
  return view.state.selection.ranges.some((range) => range.from <= line.to && range.to >= line.from);
}

function overlaps(from: number, to: number, otherFrom: number, otherTo: number): boolean {
  return from < otherTo && to > otherFrom;
}

function overlapsAny(from: number, to: number, ranges: readonly DocRange[]): boolean {
  return ranges.some((range) => overlaps(from, to, range.from, range.to));
}

function addNodeLines(view: EditorView, from: number, to: number, className: string, addLine: (pos: number, className: string) => void): void {
  const doc = view.state.doc;
  if (doc.length === 0) return;
  const first = doc.lineAt(Math.max(0, Math.min(from, doc.length))).number;
  const lastPos = Math.max(from, to - 1, 0);
  const last = doc.lineAt(Math.max(0, Math.min(lastPos, doc.length - 1))).number;
  for (let n = first; n <= last; n += 1) addLine(doc.line(n).from, className);
}

function findMentionRanges(view: EditorView): { ranges: DocRange[]; replacements: Range<Decoration>[]; blocked: DocRange[] } {
  const doc = view.state.doc.toString();
  const caret = view.state.selection.main.head;
  const ranges: DocRange[] = [];
  const replacements: Range<Decoration>[] = [];
  const blocked = ranges;
  let offset = 0;
  const names = view.state.field(mentionNamesState, false) ?? EMPTY_NAMES;
  for (const part of mentionSegments(doc, caret)) {
    if (part.kind === "text") {
      offset += part.text.length;
      continue;
    }
    const from = offset;
    const to = offset + part.raw.length;
    offset = to;
    ranges.push({ from, to });
    replacements.push(Decoration.replace({ widget: new MentionWidget(part.raw, mentionDisplay(part.mention, names)) }).range(from, to));
  }
  return { ranges, replacements, blocked };
}

function isSpace(ch: string | undefined): boolean {
  return ch === undefined || ch === "" || /\s/.test(ch);
}

function isDigit(ch: string | undefined): boolean {
  return ch !== undefined && /\d/.test(ch);
}

function inExcluded(from: number, to: number, excluded: readonly DocRange[]): boolean {
  return excluded.some((range) => overlaps(from, to, range.from, range.to));
}

function scanHighlights(view: EditorView, excluded: readonly DocRange[], addMarker: (from: number, to: number, active: boolean) => void, addContentMark: (from: number, to: number, className: string) => void): void {
  const doc = view.state.doc;
  const scanned = new Set<number>();
  for (const visible of view.visibleRanges) {
    const start = doc.lineAt(visible.from).number;
    const end = doc.lineAt(Math.min(visible.to, doc.length)).number;
    for (let n = start; n <= end; n += 1) {
      if (scanned.has(n)) continue;
      scanned.add(n);
      const line = doc.line(n);
      const re = /==(.+?)==/g;
      let match: RegExpExecArray | null;
      while ((match = re.exec(line.text)) !== null) {
        const from = line.from + match.index;
        const to = from + match[0].length;
        if (match[1] === "" || inExcluded(from, to, excluded)) continue;
        const active = touches(view, from, to);
        addMarker(from, from + 2, active);
        addContentMark(from + 2, to - 2, "cm-md-mark");
        addMarker(to - 2, to, active);
      }
    }
  }
}

function scanMaths(view: EditorView, excluded: readonly DocRange[], addContentMark: (from: number, to: number, className: string) => void, addMathMarker: (from: number, to: number) => void): void {
  const doc = view.state.doc;
  const scanned = new Set<number>();
  for (const visible of view.visibleRanges) {
    const start = doc.lineAt(visible.from).number;
    const end = doc.lineAt(Math.min(visible.to, doc.length)).number;
    for (let n = start; n <= end; n += 1) {
      if (scanned.has(n)) continue;
      scanned.add(n);
      const line = doc.line(n);
      const text = line.text;
      const taken: DocRange[] = [];

      let match: RegExpExecArray | null;
      const display = /\$\$(.+?)\$\$/g;
      while ((match = display.exec(text)) !== null) {
        const localFrom = match.index;
        const localTo = localFrom + match[0].length;
        const from = line.from + localFrom;
        const to = line.from + localTo;
        const content = match[1] ?? "";
        if (content.trim() === "" || inExcluded(from, to, excluded)) continue;
        if (isDigit(text.charAt(localTo))) continue;
        const markerLen = 2;
        addMathMarker(from, from + markerLen);
        addContentMark(from + markerLen, to - markerLen, "cm-md-math");
        addMathMarker(to - markerLen, to);
        taken.push({ from: localFrom, to: localTo });
      }

      const inline = /\$([^$]+?)\$/g;
      while ((match = inline.exec(text)) !== null) {
        const localFrom = match.index;
        const localTo = localFrom + match[0].length;
        if (taken.some((range) => overlaps(localFrom, localTo, range.from, range.to))) continue;
        const from = line.from + localFrom;
        const to = line.from + localTo;
        const content = match[1] ?? "";
        if (content === "" || isSpace(content.charAt(0)) || isSpace(content.charAt(content.length - 1))) continue;
        if (isDigit(text.charAt(localTo))) continue;
        if (text.charAt(localFrom - 1) === "$" || text.charAt(localFrom + 1) === "$") continue;
        if (inExcluded(from, to, excluded)) continue;
        addMathMarker(from, from + 1);
        addContentMark(from + 1, to - 1, "cm-md-math");
        addMathMarker(to - 1, to);
      }
    }
  }
}

function buildDecorations(view: EditorView): { decorations: DecorationSet; atomicRanges: RangeSet<Decoration> } {
  const doc = view.state.doc;
  const marks: Range<Decoration>[] = [];
  const replacements: Range<Decoration>[] = [];
  const lines: Range<Decoration>[] = [];
  const excludedCode: DocRange[] = [];
  const lineKeys = new Set<string>();

  const mention = findMentionRanges(view);
  const replacementSeed = mention.replacements;
  const blocked = mention.blocked;

  const addLine = (pos: number, className: string): void => {
    const key = `${pos}:${className}`;
    if (lineKeys.has(key)) return;
    lineKeys.add(key);
    lines.push(Decoration.line({ class: className }).range(pos));
  };
  const addMark = (from: number, to: number, className: string): void => {
    if (from >= to) return;
    marks.push(Decoration.mark({ class: className }).range(from, to));
  };
  const addReplace = (from: number, to: number, widget?: WidgetType): void => {
    if (from >= to) return;
    replacements.push((widget === undefined ? Decoration.replace({}) : Decoration.replace({ widget })).range(from, to));
  };
  const addMarker = (from: number, to: number, active: boolean): void => {
    if (from >= to) return;
    if (active) addMark(from, to, "cm-md-marker");
    else addReplace(from, to);
  };

  syntaxTree(view.state).iterate({
    enter(ref) {
      const node = ref.node;
      const name = node.name;
      const from = node.from;
      const to = node.to;
      const parent = node.parent;
      const line = doc.lineAt(from);

      if (name === "InlineCode" || name === "FencedCode" || name === "CodeBlock") excludedCode.push({ from, to });

      if (name === "Emphasis") addMark(from, to, "cm-md-em");
      if (name === "StrongEmphasis") addMark(from, to, "cm-md-strong");
      if (name === "Strikethrough") addMark(from, to, "cm-md-strike");
      if (name === "InlineCode") addMark(from, to, "cm-md-code");

      if (name === "EmphasisMark") {
        const construct = parent;
        const active = construct === null ? touches(view, from, to) : touches(view, construct.from, construct.to);
        addMarker(from, to, active);
      } else if (name === "StrikethroughMark") {
        const construct = parent;
        const active = construct === null ? touches(view, from, to) : touches(view, construct.from, construct.to);
        addMarker(from, to, active);
      } else if (name === "CodeMark" && parent?.name === "InlineCode") {
        const active = touches(view, parent.from, parent.to);
        addMarker(from, to, active);
      } else if (name === "CodeMark" && parent?.name === "FencedCode") {
        addMark(from, to, "cm-md-marker");
        const fenceLine = doc.lineAt(from).from;
        addLine(fenceLine, "cm-md-codeblock");
        if (!touches(view, parent.from, parent.to)) addLine(fenceLine, "cm-md-fence");
      } else if (name === "CodeInfo" && parent?.name === "FencedCode") {
        addMark(from, to, "cm-md-marker");
      }

      if (name === "HeaderMark" && parent !== null && parent.name.startsWith("ATXHeading")) {
        const active = touchesLine(view, from);
        let markerTo = to;
        if (doc.sliceString(markerTo, markerTo + 1) === " ") markerTo += 1;
        addMarker(from, markerTo, active);
      }

      if (name === "QuoteMark") addMarker(from, to, touchesLine(view, from));

      if (name === "LinkMark" && parent?.name === "Link") {
        const active = touches(view, parent.from, parent.to);
        addMarker(from, to, active);
      }

      if ((name === "URL" || name === "LinkTitle") && parent?.name === "Link") {
        const active = touches(view, parent.from, parent.to);
        addMarker(from, to, active);
      }

      if (name === "Link") {
        let openTo = -1;
        let closeFrom = -1;
        for (let child = node.firstChild; child !== null; child = child.nextSibling) {
          if (child.name !== "LinkMark") continue;
          const raw = doc.sliceString(child.from, child.to);
          if (raw === "[" && openTo === -1) openTo = child.to;
          if (raw === "]" && openTo !== -1 && closeFrom === -1) closeFrom = child.from;
        }
        if (openTo !== -1 && closeFrom !== -1 && openTo < closeFrom) addMark(openTo, closeFrom, "cm-md-link");
      }

      if (name === "ListMark") {
        const active = touchesLine(view, from);
        const raw = doc.sliceString(from, to);
        const bullet = raw === "-" || raw === "*" || raw === "+";
        if (active) addMark(from, to, "cm-md-list");
        else if (bullet) addReplace(from, to, bulletWidget);
        else addMark(from, to, "cm-md-list");
      }

      if (name === "TaskMarker") {
        const active = touchesLine(view, from) || touches(view, from, to);
        if (active) addMark(from, to, "cm-md-marker");
        else {
          const checked = doc.sliceString(from + 1, from + 2).toLowerCase() === "x";
          addReplace(from, to, new CheckboxWidget(from, checked));
        }
      }

      if (name === "TableDelimiter") addMark(from, to, "cm-md-marker");

      if (name === "ATXHeading1") addLine(line.from, "cm-md-h1");
      if (name === "ATXHeading2") addLine(line.from, "cm-md-h2");
      if (name === "ATXHeading3") addLine(line.from, "cm-md-h3");
      if (name === "Blockquote") addNodeLines(view, from, to, "cm-md-quote", addLine);
      if (name === "FencedCode" || name === "CodeBlock") addNodeLines(view, from, to, "cm-md-codeblock", addLine);
      if (name === "Table") addNodeLines(view, from, to, "cm-md-table", addLine);
      if (name === "TableRow" || name === "TableHeader") addNodeLines(view, from, to, "cm-md-table", addLine);
    },
  });

  scanHighlights(view, excludedCode, addMarker, addMark);
  scanMaths(view, excludedCode, addMark, (from, to) => addMark(from, to, "cm-md-marker"));

  const inlineMarks = marks.filter((range) => !overlapsAny(range.from, range.to, blocked));
  const otherReplacements = replacements.filter((range) => !overlapsAny(range.from, range.to, blocked));
  const acceptedReplacements: Range<Decoration>[] = [...replacementSeed];
  const candidates = otherReplacements.sort((a, b) => a.from - b.from || a.to - b.to);
  for (const candidate of candidates) {
    const blockedByMention = blocked.some((range) => overlaps(candidate.from, candidate.to, range.from, range.to));
    if (blockedByMention) continue;
    const blockedByReplacement = acceptedReplacements.some((range) => overlaps(candidate.from, candidate.to, range.from, range.to));
    if (blockedByReplacement) continue;
    acceptedReplacements.push(candidate);
  }

  return {
    decorations: Decoration.set([...lines, ...inlineMarks, ...acceptedReplacements], true),
    atomicRanges: Decoration.set(replacementSeed, true) as RangeSet<Decoration>,
  };
}

class LiveMarkdownPlugin {
  decorations: DecorationSet;
  atomicRanges: RangeSet<Decoration>;

  constructor(view: EditorView) {
    const built = buildDecorations(view);
    this.decorations = built.decorations;
    this.atomicRanges = built.atomicRanges;
  }

  update(update: ViewUpdate): void {
    const namesChanged = update.startState.field(mentionNamesState, false) !== update.state.field(mentionNamesState, false);
    if (update.docChanged || update.selectionSet || update.viewportChanged || update.focusChanged || namesChanged) {
      const built = buildDecorations(update.view);
      this.decorations = built.decorations;
      this.atomicRanges = built.atomicRanges;
    }
  }
}

const liveMarkdownPlugin = ViewPlugin.fromClass(LiveMarkdownPlugin, { decorations: (plugin) => plugin.decorations });

function hiddenMarkerRanges(view: EditorView): DocRange[] {
  const ranges: DocRange[] = [];
  const plugin = view.plugin(liveMarkdownPlugin);
  if (plugin === null) return ranges;
  const cursor = plugin.decorations.iter();
  while (cursor.value !== null) {
    const value = cursor.value as unknown as { isReplace?: boolean; widget?: WidgetType | null; block?: boolean };
    if (value.isReplace === true && (value.widget ?? null) === null && value.block !== true && cursor.from < cursor.to) {
      ranges.push({ from: cursor.from, to: cursor.to });
    }
    cursor.next();
  }
  return ranges;
}

function onlyHiddenMarkers(hidden: readonly DocRange[], from: number, to: number): boolean {
  if (from >= to) return false;
  for (let pos = from; pos < to; pos += 1) {
    if (!hidden.some((range) => range.from <= pos && range.to > pos)) return false;
  }
  return true;
}

function correctLineBoundary(view: EditorView, forward: boolean, extend: boolean, hidden: readonly DocRange[]): boolean {
  const state = view.state;
  const doc = state.doc;
  const selection = state.selection;
  let changed = false;
  const corrected = selection.ranges.map((range) => {
    const line = doc.lineAt(range.head);
    let head: number | null = null;
    if (forward) {
      if (range.head < line.to && onlyHiddenMarkers(hidden, range.head, line.to)) head = line.to;
    } else if (range.head > line.from && onlyHiddenMarkers(hidden, line.from, range.head)) {
      head = line.from;
    }
    if (head === null || head === range.head) return range;
    changed = true;
    if (extend) {
      return EditorSelection.range(range.anchor, head, range.goalColumn, range.bidiLevel ?? undefined, range.assoc);
    }
    return EditorSelection.cursor(head, range.assoc, range.bidiLevel ?? undefined, range.goalColumn);
  });
  if (!changed) return false;
  view.dispatch({
    selection: EditorSelection.create(corrected, selection.mainIndex),
    scrollIntoView: true,
    userEvent: "select",
  });
  return true;
}

function lineBoundary(view: EditorView, forward: boolean, extend: boolean, standard: (view: EditorView) => boolean): boolean {
  const hidden = hiddenMarkerRanges(view);
  const ran = standard(view);
  const corrected = correctLineBoundary(view, forward, extend, hidden);
  return ran || corrected;
}

function cursorLineBoundaryForwardFixed(view: EditorView): boolean {
  return lineBoundary(view, true, false, cursorLineBoundaryForward);
}

function cursorLineBoundaryBackwardFixed(view: EditorView): boolean {
  return lineBoundary(view, false, false, cursorLineBoundaryBackward);
}

function selectLineBoundaryForwardFixed(view: EditorView): boolean {
  return lineBoundary(view, true, true, selectLineBoundaryForward);
}

function selectLineBoundaryBackwardFixed(view: EditorView): boolean {
  return lineBoundary(view, false, true, selectLineBoundaryBackward);
}

export function liveMarkdown(options: LiveMarkdownOptions = {}): Extension {
  return [
    markdown({ base: markdownLanguage, addKeymap: false, pasteURLAsLink: false }),
    mentionNamesState.init(() => options.names ?? EMPTY_NAMES),
    liveMarkdownPlugin,
    EditorView.atomicRanges.of((view) => view.plugin(liveMarkdownPlugin)?.atomicRanges ?? Decoration.set([], true)),
  ];
}

export const liveMarkdownTheme = EditorView.theme({
  ".cm-md-marker": { color: "var(--faint)" },
  ".cm-md-strong": { fontWeight: "bold" },
  ".cm-md-em": { fontStyle: "italic" },
  ".cm-md-strike": { textDecoration: "line-through" },
  ".cm-md-code": { fontFamily: "var(--font-code)", backgroundColor: "var(--sunk)" },
  ".cm-md-link": { color: "var(--accent)", textDecoration: "underline" },
  ".cm-md-h1": { fontWeight: "bold", fontSize: "1.45em" },
  ".cm-md-h2": { fontWeight: "bold", fontSize: "1.2em" },
  ".cm-md-h3": { fontWeight: "bold" },
  ".cm-md-quote": { borderLeft: "3px solid var(--line)", color: "var(--muted)" },
  ".cm-md-codeblock": { fontFamily: "var(--font-code)", backgroundColor: "var(--sunk)" },
  ".cm-md-fence": { fontSize: "0.7em", lineHeight: "1" },
  ".cm-md-list": { color: "var(--accent)" },
  ".cm-md-table": { fontFamily: "var(--font-code)" },
  ".cm-md-task": {
    display: "inline-block",
    width: "1em",
    height: "1em",
    border: "1px solid var(--line)",
    borderRadius: "3px",
    backgroundColor: "var(--surface)",
    verticalAlign: "-0.15em",
  },
  ".cm-md-task[aria-checked=\"true\"]": { borderColor: "var(--accent)", backgroundColor: "var(--accent)" },
  ".cm-md-mark": { backgroundColor: "var(--accent-wash)" },
  ".cm-md-math": { fontFamily: "var(--font-code)", color: "var(--accent)" },
  ".cm-md-mention": { color: "var(--accent)", backgroundColor: "var(--sunk)" },
});

export const liveMarkdownKeymap: readonly KeyBinding[] = [
  { key: "End", run: cursorLineBoundaryForwardFixed, preventDefault: true },
  { key: "Shift-End", run: selectLineBoundaryForwardFixed, preventDefault: true },
  { key: "Home", run: cursorLineBoundaryBackwardFixed, preventDefault: true },
  { key: "Shift-Home", run: selectLineBoundaryBackwardFixed, preventDefault: true },
  { key: "Enter", run: insertNewlineContinueMarkup },
  { key: "Shift-Enter", run: insertNewlineContinueMarkup },
  { key: "Backspace", run: deleteMarkupBackward },
  ...defaultKeymap,
];
