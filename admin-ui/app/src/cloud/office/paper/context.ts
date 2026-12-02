import type { Command, EditorState } from "prosemirror-state";
import { NodeSelection } from "prosemirror-state";
import { addColumnAfter, addColumnBefore, addRowAfter, addRowBefore, deleteColumn, deleteRow, deleteTable } from "prosemirror-tables";
import type { EditorView } from "prosemirror-view";
import type { MenuCommand } from "@/lib/context-menu";
import type { MessageKey, Vars } from "@/lib/i18n";
import { schema } from "@/mdx/schema";
import { removeMark } from "./commands";
import { targetOf } from "./fields";

export function contextSections(
  state: EditorState,
  view: EditorView,
  t: (key: MessageKey, vars?: Vars) => string,
  run: (cmd: Command) => boolean,
): MenuCommand[][] {
  const sections: MenuCommand[][] = [];
  const target = targetOf(state);

  if (target !== null && target.kind === "mark" && target.mark.type.name === "link") {
    const href: unknown = target.mark.attrs["href"];
    if (typeof href === "string") {
      sections.push([
        { id: "link-open", label: t("paper.menu.openLink"), onSelect: () => window.open(href, "_blank", "noopener") },
        { id: "link-copy", label: t("paper.menu.copyLink"), onSelect: () => void navigator.clipboard?.writeText(href) },
        { id: "link-remove", label: t("paper.menu.removeLink"), onSelect: () => run(removeMark(schema.marks.link!)) },
      ]);
    }
  }

  if (target !== null && target.kind === "mark" && target.mark.type.name === "comment") {
    sections.push([{ id: "comment-resolve", label: t("paper.field.resolve"), onSelect: () => run(removeMark(schema.marks.comment!)) }]);
  }

  if (
    target !== null &&
    target.kind === "node" &&
    state.selection instanceof NodeSelection &&
    (target.node.type.name === "image" || target.node.type.name === "figure")
  ) {
    sections.push([
      { id: "node-remove", label: t("paper.menu.removeNode"), danger: true, onSelect: () => view.dispatch(view.state.tr.deleteSelection()) },
    ]);
  }

  const $from = state.selection.$from;
  let inTable = false;
  for (let d = $from.depth; d > 0; d--) {
    if ($from.node(d).type.name === "table") {
      inTable = true;
      break;
    }
  }
  if (inTable) {
    const table: readonly (readonly [string, MessageKey, Command, boolean])[] = [
      ["table-row-before", "paper.table.rowBefore", addRowBefore, false],
      ["table-row-after", "paper.table.rowAfter", addRowAfter, false],
      ["table-column-before", "paper.table.columnBefore", addColumnBefore, false],
      ["table-column-after", "paper.table.columnAfter", addColumnAfter, false],
      ["table-delete-row", "paper.table.deleteRow", deleteRow, false],
      ["table-delete-column", "paper.table.deleteColumn", deleteColumn, false],
      ["table-delete", "paper.table.delete", deleteTable, true],
    ];
    sections.push(
      table.map(([id, key, cmd, danger]) => ({
        id,
        label: t(key),
        danger,
        hidden: !cmd(state),
        onSelect: () => run(cmd),
      })),
    );
  }

  return sections;
}
