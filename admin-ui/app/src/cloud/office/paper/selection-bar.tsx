/* The bar over picked text in a native LosOS document or presentation. It
 * is the same bar Notes uses (components/quick-actions.tsx): formatting,
 * links, mentions, copy, the extras other parts add, and Ask AI on the box.
 * The commands here are the ProseMirror ones the strip uses, so one undo
 * takes a press back. */

import * as React from "react";

import { TextSelection, type Command, type EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { insideQuickActions, QuickActions } from "@/components/quick-actions";
import { toast } from "@/components/ui/toast";
import { copyText } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { mentionText, searchMentions, type Mention } from "@/lib/mentions";
import { quickActionsFor, type QuickSection } from "@/lib/quick-actions";
import { applyMark, clearFormatting, markActive, marks as M, nodes as N, toggle, today, type MarkName } from "./commands";
import { STEP } from "./sync";
import { At, Bold, CircleCheck, Code, Copy, Delete, File, Folder, Highlighter, Italic, Link, MessageSquare, Strikethrough, User } from "@keyline-icons/react";

const FORMATS: ReadonlyArray<readonly [MarkName, typeof Bold, "office.tool.bold" | "office.tool.italic" | "office.tool.strikethrough" | "office.md.highlight" | "office.md.code", readonly string[] | undefined]> = [
  ["strong", Bold, "office.tool.bold", ["Mod", "B"]],
  ["em", Italic, "office.tool.italic", ["Mod", "I"]],
  ["strike", Strikethrough, "office.tool.strikethrough", ["Mod", "Shift", "X"]],
  ["highlight", Highlighter, "office.md.highlight", ["Mod", "Shift", "H"]],
  ["code", Code, "office.md.code", ["Mod", "E"]],
];

function rectOf(left: number, top: number, right: number, bottom: number): DOMRect {
  return DOMRect.fromRect({ x: left, y: top, width: Math.max(0, right - left), height: Math.max(0, bottom - top) });
}

function target(value: string): string {
  const v = value.trim();
  const full = /^[a-z][a-z0-9+.-]*:/i.test(v) || v.startsWith("/") || v.startsWith("#") ? v : `https://${v}`;
  return /[\s()]/.test(full) ? `<${full}>` : full;
}

export function SelectionBar({
  view,
  state,
  me,
  name,
  path,
  readOnly,
  onComment,
}: {
  view: EditorView | null;
  state: EditorState | null;
  me: string;
  name: string;
  path: string;
  readOnly: boolean;
  /** Paper posts what was written to chat before marking the words. Without
   *  it the bar just makes a local comment mark, as in slides and templates. */
  onComment?: (text: string) => void;
}) {
  const t = useT();
  const [dismissed, setDismissed] = React.useState<string | null>(null);
  const picked = React.useRef(new Map<string, Mention>());
  const main = state?.selection;
  const key = main === undefined || !(main instanceof TextSelection) ? "" : `${main.from}:${main.to}`;
  const from = main !== undefined && main instanceof TextSelection ? main.from : 0;
  const to = main !== undefined && main instanceof TextSelection ? main.to : 0;
  const text = state != null && main !== undefined && !main.empty ? state.doc.textBetween(from, to, " ") : "";

  let anchor: DOMRect | null = null;
  if (view !== null && state != null && text.trim() !== "" && dismissed !== key) {
    const focused = view.hasFocus() || insideQuickActions(document.activeElement);
    const a = focused ? view.coordsAtPos(from, 1) : null;
    const b = focused ? view.coordsAtPos(to, -1) : null;
    const box = view.dom.getBoundingClientRect();
    if (a !== null && b !== null && b.bottom > box.top && a.top < box.bottom) {
      const content = box;
      const oneLine = Math.abs(a.top - b.top) < 4;
      anchor = oneLine
        ? rectOf(a.left, Math.max(a.top, box.top), b.right, b.bottom)
        : rectOf(Math.max(content.left, box.left), Math.max(a.top, box.top), Math.min(content.right, box.right), Math.min(b.bottom, box.bottom));
    }
  }

  React.useEffect(() => {
    if (dismissed !== null && dismissed !== key) setDismissed(null);
  }, [dismissed, key]);

  const run = (command: Command) => {
    if (view === null) return;
    command(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    view.focus();
  };
  const replace = (insert: string, select: "after" | "inside" = "after") => {
    if (view === null) return;
    const tr = view.state.tr.insertText(insert, from, to);
    tr.setSelection(
      select === "after" ? TextSelection.create(tr.doc, from + insert.length) : TextSelection.create(tr.doc, from, from + insert.length),
    );
    view.dispatch(tr.setMeta(STEP, true));
    view.focus();
  };
  const editing = !readOnly;
  const sections: QuickSection[] = [
    FORMATS.map(([mark, icon, label, keys]) => ({
      id: mark,
      label: t(label),
      icon,
      keys,
      pressed: state != null && markActive(state, mark),
      hidden: !editing,
      onSelect: () => run(toggle(mark)),
    })),
    [
      {
        kind: "prompt",
        id: "link",
        label: t("quick.link"),
        icon: Link,
        placeholder: t("quick.link.placeholder"),
        hidden: !editing,
        onSubmit: (value) => run(applyMark(M["link"]!.create({ href: target(value) }), text)),
      },
      {
        kind: "prompt",
        id: "mention",
        label: t("quick.mention"),
        icon: At,
        placeholder: t("quick.mention.placeholder"),
        hidden: !editing,
        suggest: async (q, signal) => {
          const list = await searchMentions(q, signal);
          picked.current = new Map(list.map((m) => [m.id, m]));
          return list.map((m) => ({ id: m.id, label: m.label, detail: m.detail, icon: m.kind === "person" ? User : m.kind === "issue" ? CircleCheck : m.kind === "file" && m.dir ? Folder : File }));
        },
        onSubmit: (_value, choice) => {
          const m = choice === undefined ? undefined : picked.current.get(choice.id);
          if (m === undefined) return;
          if (m.kind === "person" && view !== null) {
            const tr = view.state.tr.replaceWith(from, to, N["mention"]!.create({ login: m.person.name }));
            view.dispatch(tr.setMeta(STEP, true));
            view.focus();
          } else if (m.kind !== "person") {
            run(applyMark(M["link"]!.create({ href: m.href }), mentionText(m).replace(/^\[|\]$/g, "")));
          }
        },
      },
      {
        kind: "prompt",
        id: "comment",
        label: t("paper.insert.comment"),
        icon: MessageSquare,
        placeholder: t("paper.comment.placeholder"),
        hidden: !editing,
        onSubmit: (value) => {
          const said = value.trim();
          if (said === "") return;
          if (onComment !== undefined) onComment(said);
          else run(applyMark(M["comment"]!.create({ text: said, author: me, date: today() }), said));
        },
      },
      {
        id: "clearFormatting",
        label: t("paper.format.clear"),
        icon: Delete,
        hidden: !editing,
        onSelect: () => run(clearFormatting),
      },
    ],
    [
      {
        id: "copy",
        label: t("quick.copy"),
        icon: Copy,
        keys: ["Mod", "C"],
        onSelect: () =>
          void copyText(text).then((ok) =>
            ok ? toast.done(t("menu.copied")) : toast.error(t("menu.copyFailed"), undefined, { help: "index" }),
          ),
      },
    ],
    quickActionsFor("text.selection", { text, app: "office", path }),
  ];

  return (
    <QuickActions
      anchor={anchor}
      label={t("quick.text")}
      sections={sections}
      ask={{
        context: "office",
        sources: () => [{ title: name, text }],
        onUse: editing ? (answer) => replace(answer.trim(), "inside") : undefined,
      }}
      onReturn={() => view?.focus()}
      onDismiss={() => setDismissed(key)}
      ceiling={() => view?.dom.getBoundingClientRect().top ?? 0}
    />
  );
}
