/* The tool bar floating at the bottom of the canvas, as in Figma: pick and
 * hand, then what a click puts down (text, a note, a shape, a group, a web
 * link, a file from LosOS Cloud, a device, a machine, a template). A tool
 * stays armed for one card; Esc puts it away. */

import * as React from "react";
import { CloudPicker } from "@/components/cloud-picker";
import { useT } from "@/lib/i18n-react";
import { Cursor, File, Frame, HandOpen, LayoutDashboard, Link, Monitor, Server, Shapes, StickyNote, Type } from "@keyline-icons/react";
import { ops } from "../ops";
import { store, useDiagram } from "../store";
import { DeviceMenu, MachineMenu, ShapeMenu, TemplateMenu } from "./insert";
import { ToolButton } from "./tool-button";

function Divider() {
  return <span className="mx-1 h-5 w-px bg-line" aria-hidden="true" />;
}

export function ToolBar() {
  const s = useDiagram();
  const t = useT();
  const [picking, setPicking] = React.useState(false);
  const arm = s.ui.arm;
  const idle = arm === null;
  return (
    <div
      role="toolbar"
      aria-label={t("dg.tool.bar")}
      className="dg-tool-bar pointer-events-auto flex max-w-full items-center gap-0.5 overflow-x-auto rounded-xl border border-line bg-surface p-1 shadow-pop *:shrink-0"
      data-testid="tool-bar"
    >
      <ToolButton icon={Cursor} label={t("dg.tool.select")} keys="V" active={idle && s.ui.tool === "select"} onClick={() => ops().cards.tool("select")} testId="tool-select" />
      <ToolButton icon={HandOpen} label={t("dg.tool.hand")} keys="H" active={idle && s.ui.tool === "hand"} onClick={() => ops().cards.tool("hand")} testId="tool-hand" />
      <Divider />
      <ToolButton icon={Type} label={t("dg.tool.text")} keys="T" active={arm?.kind === "text"} onClick={() => ops().cards.arm({ kind: "text" })} testId="tool-text" />
      <ToolButton icon={StickyNote} label={t("dg.tool.note")} keys="N" active={arm?.kind === "note"} onClick={() => ops().cards.arm({ kind: "note" })} testId="tool-note" />
      <ShapeMenu icon={Shapes} armed={arm} />
      <ToolButton icon={Frame} label={t("dg.tool.group")} keys="G" active={arm?.kind === "group"} onClick={() => ops().cards.arm({ kind: "group" })} testId="tool-group" />
      <ToolButton icon={Link} label={t("dg.tool.link")} keys="L" active={arm?.kind === "link"} onClick={() => ops().cards.arm({ kind: "link" })} testId="tool-link" />
      {s.cloud && <ToolButton icon={File} label={t("dg.tool.file")} active={arm?.kind === "file"} onClick={() => setPicking(true)} testId="tool-file" />}
      <Divider />
      <DeviceMenu icon={Server} armed={arm} />
      <MachineMenu icon={Monitor} armed={arm} />
      <TemplateMenu icon={LayoutDashboard} armed={arm} />
      {s.cloud && (
        <CloudPicker
          open={picking}
          onOpenChange={setPicking}
          action={t("dg.tool.place")}
          title={t("dg.tool.file")}
          onPick={(entries) => {
            const e = entries[0];
            if (e) {
              const c = store().camera.centre();
              ops().cards.add({ kind: "file", file: e.path }, c.x, c.y);
            }
          }}
        />
      )}
    </div>
  );
}
