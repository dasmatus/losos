/* The tool bar's menus: a shape, a device, a template or a machine on the
 * mesh. Picking one arms the canvas; the next click puts it down there. */

import type * as React from "react";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { StatusDot } from "@/components/ui/badge";
import { outline, Shapes } from "../canvas/shapes";
import { replicaTone } from "../canvas/machines";
import { deviceKinds } from "../devices";
import { ops } from "../ops";
import { type Arm, useDiagram } from "../store";
import { ToolButton } from "./tool-button";

export function shapeName(shape: string): MessageKey {
  return (shape === "predefined-process" ? "dg.shape.process" : shape ? `dg.shape.${shape}` : "dg.shape.card") as MessageKey;
}

function ShapePreview({ shape }: { shape: string }) {
  const o = outline(shape || undefined, 34, 24);
  return (
    <svg viewBox="-2 -2 38 28" className="size-6 shrink-0" aria-hidden="true">
      <path d={o.d} className="dg-menu-shape" />
      {o.inner && <path d={o.inner} className="dg-menu-shape inner" />}
    </svg>
  );
}

function Menu({ icon, label, keys, testId, active, children }: { icon: IconComponent; label: string; keys?: string; testId: string; active: boolean; children: React.ReactNode }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<ToolButton icon={icon} label={label} keys={keys} active={active} testId={testId} />} />
      <DropdownMenuContent side="top" align="center" sideOffset={10} className="max-h-[60vh] overflow-y-auto">
        {children}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function ShapeMenu({ icon, armed }: { icon: IconComponent; armed: Arm | null }) {
  const t = useT();
  return (
    <Menu icon={icon} label={t("dg.tool.shape")} keys="R" testId="tool-shape" active={armed?.kind === "shape"}>
      {["", ...Shapes.all.filter((s) => s !== "note")].map((shape) => (
        <DropdownMenuItem key={shape || "card"} data-testid={`shape-${shape || "card"}`} onClick={() => ops().cards.arm({ kind: "shape", shape })}>
          <ShapePreview shape={shape} />
          {t(shapeName(shape))}
        </DropdownMenuItem>
      ))}
    </Menu>
  );
}

export function DeviceMenu({ icon, armed }: { icon: IconComponent; armed: Arm | null }) {
  const t = useT();
  return (
    <Menu icon={icon} label={t("dg.tool.device")} testId="tool-device" active={armed?.kind === "device"}>
      {deviceKinds().map((k) => (
        <DropdownMenuItem key={k.key} data-testid={`device-${k.key}`} onClick={() => ops().cards.arm({ kind: "device", device: k.key })}>
          <KeylineIcon icon={k.icon} size={18} />
          {t(k.name)}
        </DropdownMenuItem>
      ))}
    </Menu>
  );
}

export function TemplateMenu({ icon, armed }: { icon: IconComponent; armed: Arm | null }) {
  const t = useT();
  const s = useDiagram();
  return (
    <Menu icon={icon} label={t("dg.tool.template")} testId="tool-template" active={armed?.kind === "template"}>
      {s.core.templates().map(({ key }) => (
        <DropdownMenuItem key={key} data-testid={`template-${key}`} onClick={() => ops().cards.arm({ kind: "template", key })}>
          {t(`dg.template.${key}` as MessageKey)}
        </DropdownMenuItem>
      ))}
    </Menu>
  );
}

export function MachineMenu({ icon, armed }: { icon: IconComponent; armed: Arm | null }) {
  const t = useT();
  const s = useDiagram();
  const m = s.machines;
  if (m.state === "off") return null;
  return (
    <Menu icon={icon} label={t("dg.tool.machine")} testId="tool-machine" active={armed?.kind === "machine"}>
      <DropdownMenuItem data-testid="machine-new" onClick={() => ops().cards.arm({ kind: "machine" })}>
        {t("dg.machine.plan")}
      </DropdownMenuItem>
      {m.state === "ready" && m.machines.length > 0 && <DropdownMenuLabel>{t("dg.tool.machines")}</DropdownMenuLabel>}
      {m.state === "ready" &&
        m.machines.map((x) => (
          <DropdownMenuItem key={x.order} data-testid={`machine-${x.order}`} onClick={() => ops().cards.arm({ kind: "machine", name: x.name, image: x.image, imageName: x.imageName, order: x.order })}>
            <StatusDot state={x.replicas[0] ? replicaTone(x.replicas[0].status) : "idle"} />
            {x.name}
          </DropdownMenuItem>
        ))}
    </Menu>
  );
}
