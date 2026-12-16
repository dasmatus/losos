/* The picked arrows' properties: colour, line, route, which ends have a
 * head and its shape, and one arrow's label. */

import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Input } from "@/components/ui/input";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { ArrowEdge, ArrowPatch } from "../core";
import { ops } from "../ops";
import { Row, Section } from "./fields";
import { Swatches } from "./swatches";

function shared(arrows: ArrowEdge[], read: (e: ArrowEdge) => string): string {
  const all = new Set(arrows.map(read));
  return all.size === 1 ? [...all][0]! : "mixed";
}

function endsOf(e: ArrowEdge): string {
  const to = (e.toEnd ?? "arrow") === "arrow";
  const from = e.fromEnd === "arrow";
  return to && from ? "both" : to ? "to" : from ? "from" : "none";
}

function heads(): [string, MessageKey][] {
  return [
    ["", "dg.head.triangle"],
    ["triangle-outline", "dg.head.triangleOutline"],
    ["thin-triangle", "dg.head.thin"],
    ["halved-triangle", "dg.head.halved"],
    ["diamond", "dg.head.diamond"],
    ["diamond-outline", "dg.head.diamondOutline"],
    ["circle", "dg.head.circle"],
    ["circle-outline", "dg.head.circleOutline"],
    ["blunt", "dg.head.blunt"],
  ];
}

export function ArrowProps({ arrows }: { arrows: ArrowEdge[] }) {
  const t = useT();
  const ids = arrows.map((e) => e.id);
  const set = (patch: ArrowPatch) => ops().cards.restyle({ nodes: [], edges: ids }, {}, patch);
  const style = (key: string, v: string) => set({ styleAttributes: { [key]: v || null } });
  const one = arrows.length === 1 ? arrows[0] : undefined;
  return (
    <>
      <Section title={t("dg.props.stroke")} testId="props-arrow">
        <Swatches value={shared(arrows, (e) => e.color ?? "")} onChange={(color) => set({ color })} />
        <Row label={t("dg.style.line")}>
          <NativeSelect aria-label={t("dg.style.line")} value={shared(arrows, (e) => e.styleAttributes?.["path"] ?? "")} onChange={(e) => style("path", e.target.value)}>
            <NativeSelectOption value="">{t("dg.line.solid")}</NativeSelectOption>
            <NativeSelectOption value="dotted">{t("dg.line.dotted")}</NativeSelectOption>
            <NativeSelectOption value="short-dashed">{t("dg.line.shortDashed")}</NativeSelectOption>
            <NativeSelectOption value="long-dashed">{t("dg.line.longDashed")}</NativeSelectOption>
          </NativeSelect>
        </Row>
        <Row label={t("dg.style.route")}>
          <NativeSelect aria-label={t("dg.style.route")} value={shared(arrows, (e) => e.styleAttributes?.["pathfindingMethod"] ?? "")} onChange={(e) => style("pathfindingMethod", e.target.value)}>
            <NativeSelectOption value="">{t("dg.route.curve")}</NativeSelectOption>
            <NativeSelectOption value="direct">{t("dg.route.straight")}</NativeSelectOption>
            <NativeSelectOption value="square">{t("dg.route.square")}</NativeSelectOption>
          </NativeSelect>
        </Row>
        <Row label={t("dg.style.ends")}>
          <NativeSelect
            aria-label={t("dg.style.ends")}
            value={shared(arrows, endsOf)}
            onChange={(e) => {
              const v = e.target.value;
              set({ toEnd: v === "to" || v === "both" ? "arrow" : "none", fromEnd: v === "from" || v === "both" ? "arrow" : "none" });
            }}
          >
            {(["to", "from", "both", "none"] as const).map((v) => (
              <NativeSelectOption key={v} value={v}>
                {t(`dg.ends.${v}`)}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Row>
        <Row label={t("dg.style.head")}>
          <NativeSelect aria-label={t("dg.style.head")} value={shared(arrows, (e) => e.styleAttributes?.["arrow"] ?? "")} onChange={(e) => style("arrow", e.target.value)}>
            {heads().map(([v, k]) => (
              <NativeSelectOption key={v || "triangle"} value={v}>
                {t(k)}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Row>
      </Section>
      {one && (
        <Section title={t("dg.style.label")}>
          <Input
            key={one.id}
            aria-label={t("dg.style.label")}
            defaultValue={one.label ?? ""}
            onBlur={(e) => e.target.value !== (one.label ?? "") && ops().cards.updateArrow(one.id, { label: e.target.value || null })}
            onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()}
          />
        </Section>
      )}
    </>
  );
}
