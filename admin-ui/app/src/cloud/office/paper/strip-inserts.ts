/* What the strip's Insert menu puts on the page. Each one goes in and is
 * selected, so its fields come up under the strip (fields.tsx). The palette
 * lists them too, as "Insert table" and so on. */

import type { Command } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import type { MessageKey } from "@/lib/i18n";
import {
  applyMark,
  codeBlock,
  insertBlock,
  insertColumns,
  insertContainer,
  insertFootnote,
  insertNode,
  insertPageEdge,
  insertTable,
  insertTabs,
  marks,
  nodes,
  today,
} from "./commands";
import { insertFigureBox, insertList, insertRef } from "./figure-commands";
import type { Kind } from "./new";
import { STEP } from "./sync";
import { askPick } from "./tracker-insert";

export interface InsertItem {
  id: string;
  label: MessageKey;
  run: () => void;
  /** A rule after it in the menu. */
  sep?: boolean;
}

interface InsertContext {
  view: EditorView | null;
  kind: Kind;
  me: string;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
  onPicture: () => void;
}

type Only = "paper" | "slides" | undefined;

/** The inserts that fit this kind of document, in the menu's order. */
export function insertItems({ view, kind, me, t, onPicture }: InsertContext): InsertItem[] {
  const run = (cmd: Command) => {
    if (view === null) return;
    cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    view.focus();
  };
  const all: [InsertItem, Only][] = [
    [{ id: "table", label: "paper.insert.table", run: () => run(insertTable()) }, undefined],
    [{ id: "picture", label: "paper.insert.picture", run: onPicture }, undefined],
    [{ id: "chart", label: "paper.insert.chart", run: () => run(insertBlock(nodes["chart"]!.create({ type: "bar", data: t("paper.chart.sample") }))) }, undefined],
    [{ id: "equation", label: "paper.insert.equation", run: () => run(insertBlock(nodes["equation"]!.create({ tex: "", form: "dollar" }))) }, undefined],
    [{ id: "math", label: "paper.insert.math", run: () => run(insertNode(nodes["math"]!.create({ tex: "", form: "dollar" }))) }, undefined],
    [{ id: "rule", label: "paper.insert.rule", run: () => run(insertBlock(nodes["horizontal_rule"]!.create())), sep: true }, undefined],
    [{ id: "callout", label: "paper.insert.callout", run: () => run(insertContainer("callout", { type: "note" })) }, undefined],
    [{ id: "details", label: "paper.insert.details", run: () => run(insertContainer("details", { summary: t("paper.view.details") })) }, undefined],
    [{ id: "columns", label: "paper.insert.columns", run: () => run(insertColumns()) }, undefined],
    [{ id: "tabs", label: "paper.insert.tabs", run: () => run(insertTabs(t("paper.word.tab", { n: 1 }), t("paper.word.tab", { n: 2 }))) }, undefined],
    [{ id: "codeBlock", label: "office.md.codeBlock", run: () => run(codeBlock), sep: true }, undefined],
    [{ id: "figureBox", label: "paper.insert.figureBox", run: () => run(insertFigureBox(t("paper.view.caption"))) }, undefined],
    [{ id: "ref", label: "paper.insert.ref", run: () => run(insertRef), sep: true }, undefined],
    [{ id: "toc", label: "paper.insert.toc", run: () => run(insertBlock(nodes["toc"]!.create({ title: "" }))) }, "paper"],
    [{ id: "lof", label: "paper.insert.lof", run: () => run(insertList("figure")) }, "paper"],
    [{ id: "lot", label: "paper.insert.lot", run: () => run(insertList("table")) }, "paper"],
    [{ id: "pageBreak", label: "paper.insert.pageBreak", run: () => run(insertBlock(nodes["page_break"]!.create())) }, "paper"],
    [{ id: "header", label: "paper.insert.header", run: () => run(insertPageEdge("page_header")) }, "paper"],
    [{ id: "footer", label: "paper.insert.footer", run: () => run(insertPageEdge("page_footer", [nodes["page_number"]!.create()])) }, "paper"],
    [{ id: "pageNumber", label: "paper.insert.pageNumber", run: () => run(insertNode(nodes["page_number"]!.create())), sep: true }, "paper"],
    [{ id: "footnote", label: "paper.insert.footnote", run: () => run(insertFootnote) }, undefined],
    [
      {
        id: "comment",
        label: "paper.insert.comment",
        run: () => run(applyMark(marks["comment"]!.create({ text: t("paper.comment.new"), author: me, date: today() }), t("paper.insert.comment"))),
      },
      undefined,
    ],
    [{ id: "mention", label: "paper.insert.mention", run: () => run(insertNode(nodes["mention"]!.create({ login: me }))) }, undefined],
    [{ id: "date", label: "paper.insert.date", run: () => run(insertNode(nodes["date"]!.create({ value: today(), format: "long" }))) }, undefined],
    [{ id: "issue", label: "paper.insert.issue", run: () => view !== null && askPick(view, { kind: "issue" }) }, undefined],
    [{ id: "board", label: "paper.insert.board", run: () => view !== null && askPick(view, { kind: "board" }) }, undefined],
    [{ id: "embed", label: "paper.insert.embed", run: () => run(insertNode(nodes["embed"]!.create({ href: "https://", title: "" }))) }, undefined],
    [{ id: "notes", label: "paper.insert.notes", run: () => run(insertContainer("notes")) }, "slides"],
  ];
  return all.filter(([, only]) => only === undefined || only === kind).map(([item]) => item);
}
