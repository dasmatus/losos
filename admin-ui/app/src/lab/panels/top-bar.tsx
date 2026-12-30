/* The bar along the top of the diagram's card: the layers panel's switch,
 * the File menu, the diagram's name and where it lives, undo and redo, who
 * else has it open, ordering the hardware on it, the zoom, and the
 * properties panel's switch. */

import * as React from "react";
import { Hint } from "@/components/hint";
import { StatusDot } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Faces } from "@/cloud/collab/faces";
import { useT } from "@/lib/i18n-react";
import { Minus, PanelLeft, PanelRight, Plus, Redo, ShoppingCart, Undo } from "@keyline-icons/react";
import { ops } from "../ops";
import { OrderDialog } from "../order-dialog";
import { store, useDiagram } from "../store";
import { FileMenu } from "./file-menu";
import { ToolButton } from "./tool-button";

function Live() {
  const s = useDiagram("people");
  const t = useT();
  const l = s.live;
  if (!l) return null;
  return (
    <div className="flex items-center gap-2 text-[12px] text-ink" data-testid="live-people">
      {l.state !== "live" && (
        <span className="inline-flex items-center gap-1.5" role="status">
          <StatusDot state={l.state === "offline" ? "warn" : "pending"} />
          {l.state === "offline" ? t("dg.live.offline") : t("dg.live.connecting")}
        </span>
      )}
      {l.readOnly && <span>{t("dg.live.viewOnlyShort")}</span>}
      {l.people.length > 0 && <Faces people={l.people} me={l.myAddress} />}
    </div>
  );
}

function Zoom() {
  const s = useDiagram("cam");
  const t = useT();
  return (
    <div className="flex items-center" role="group" aria-label={t("dg.zoom.label")}>
      <ToolButton icon={Minus} label={t("dg.zoom.out")} onClick={() => s.camera.zoomBy(1 / 1.25)} testId="zoom-out" />
      <Hint text={t("dg.zoom.fit")} silent forward>
        <Button variant="ghost" size="sm" className="min-w-12 px-1 text-[12px] text-ink tabular-nums" onClick={() => store().fit()} data-testid="zoom-fit">
          {Math.round(s.cam.k * 100)}%
        </Button>
      </Hint>
      <ToolButton icon={Plus} label={t("dg.zoom.in")} onClick={() => s.camera.zoomBy(1.25)} testId="zoom-in" />
    </div>
  );
}

export function TopBar() {
  const s = useDiagram();
  const t = useT();
  const [ordering, setOrdering] = React.useState(false);
  const live = s.live !== null;
  const where = s.live?.from ? t("dg.where.shared", { owner: s.live.from.owner, box: s.live.from.box }) : (s.cloudFile?.path ?? t("dg.where.browser"));
  return (
    <div className="flex h-11 shrink-0 items-center gap-1 border-b border-line bg-surface px-1.5" data-testid="top-bar">
      <ToolButton icon={PanelLeft} label={t("dg.layers.toggle")} active={s.ui.layers} quiet onClick={() => s.setUi({ layers: !s.ui.layers })} testId="toggle-layers" />
      <FileMenu />
      <div className="flex min-w-0 flex-1 px-1">
        <Hint text={where}>
          <span className="truncate text-[13px] font-semibold text-ink" data-testid="diagram-title">
            {s.snap.name || t("dg.props.untitled")}
          </span>
        </Hint>
      </div>
      <Live />
      <ToolButton icon={Undo} label={t("dg.undo")} keys="Ctrl Z" disabled={!live && !s.snap.canUndo} onClick={() => ops().arrange.undo()} testId="undo" />
      <ToolButton icon={Redo} label={t("dg.redo")} keys="Ctrl Shift Z" disabled={!live && !s.snap.canRedo} onClick={() => ops().arrange.redo()} testId="redo" />
      {s.ordering?.enabled && <ToolButton icon={ShoppingCart} label={t("dg.order.button")} onClick={() => setOrdering(true)} testId="order" />}
      <Zoom />
      <ToolButton icon={PanelRight} label={t("dg.props.toggle")} active={s.ui.props} quiet onClick={() => s.setUi({ props: !s.ui.props })} testId="toggle-props" />
      <OrderDialog open={ordering} onOpenChange={setOrdering} />
    </div>
  );
}
