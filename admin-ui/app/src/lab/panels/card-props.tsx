/* The picked cards' properties: a group's name, where one is and how big, what kind of
 * device it is, its fill, shape, border and the alignment of its words. A
 * change goes to every card picked. */

import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useT } from "@/lib/i18n-react";
import { TextAlignCenter, TextAlignEnd, TextAlignStart } from "@keyline-icons/react";
import { Shapes } from "../canvas/shapes";
import type { CardNode, Picked } from "../core";
import { deviceKinds, deviceOf } from "../devices";
import { ops } from "../ops";
import { NumberField, Row, Section, Segmented } from "./fields";
import { shapeName } from "./insert";
import { Swatches } from "./swatches";

/** The value every card shares, or "mixed". */
function shared(cards: CardNode[], read: (n: CardNode) => string): string {
  const all = new Set(cards.map(read));
  return all.size === 1 ? [...all][0]! : "mixed";
}

/** A group's name; Enter or leaving the field keeps it. */
function GroupName({ n }: { n: CardNode }) {
  const t = useT();
  const name = n.label ?? "";
  return (
    <Section title={t("dg.props.name")} testId="props-group-name">
      <Input
        key={n.id + name}
        aria-label={t("dg.edit.groupLabel")}
        defaultValue={name}
        placeholder={t("dg.card.group")}
        onBlur={(e) => e.target.value.trim() !== name && ops().cards.update(n.id, { label: e.target.value.trim() })}
        onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
        data-testid="group-name"
      />
    </Section>
  );
}

function Geometry({ n }: { n: CardNode }) {
  const t = useT();
  const set = (patch: Partial<CardNode>) => ops().arrange.resize(n.id, { x: n.x, y: n.y, width: n.width, height: n.height, ...patch }, ops().arrange.gesture());
  return (
    <Section title={t("dg.props.frame")} testId="props-frame">
      <div className="grid grid-cols-2 gap-1.5">
        <NumberField label="X" value={n.x} onCommit={(x) => set({ x })} />
        <NumberField label="Y" value={n.y} onCommit={(y) => set({ y })} />
        <NumberField label="W" value={n.width} onCommit={(width) => set({ width })} />
        <NumberField label="H" value={n.height} onCommit={(height) => set({ height })} />
      </div>
    </Section>
  );
}

export function CardProps({ cards, sel }: { cards: CardNode[]; sel: Picked }) {
  const t = useT();
  const one = cards.length === 1 ? cards[0] : undefined;
  const texts = cards.filter((n) => n.type === "text" && !deviceOf(n.losos));
  const device = one ? deviceOf(one.losos) : null;
  const style = (key: string, v: string) => ops().cards.restyle({ nodes: sel.nodes, edges: [] }, { styleAttributes: { [key]: v || null } }, {});
  return (
    <>
      {one?.type === "group" && <GroupName n={one} />}
      {one && <Geometry n={one} />}
      {one && device && (
        <Section title={t("dg.props.device")}>
          <NativeSelect
            aria-label={t("dg.props.device")}
            value={device.key}
            onChange={(e) => ops().cards.update(one.id, { losos: { device: { type: e.target.value } } })}
          >
            {deviceKinds().map((k) => (
              <NativeSelectOption key={k.key} value={k.key}>
                {t(k.name)}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Section>
      )}
      <Section title={t("dg.props.fill")} testId="props-fill">
        <Swatches value={shared(cards, (n) => n.color ?? "")} onChange={(color) => ops().cards.restyle({ nodes: sel.nodes, edges: [] }, { color }, {})} />
      </Section>
      <Section title={t("dg.props.look")}>
        {texts.length === cards.length && (
          <Row label={t("dg.style.shape")}>
            <NativeSelect aria-label={t("dg.style.shape")} value={shared(texts, (n) => n.styleAttributes?.["shape"] ?? "")} onChange={(e) => style("shape", e.target.value)}>
              {["", ...Shapes.all].map((s) => (
                <NativeSelectOption key={s || "card"} value={s}>
                  {t(shapeName(s))}
                </NativeSelectOption>
              ))}
            </NativeSelect>
          </Row>
        )}
        <Row label={t("dg.style.border")}>
          <NativeSelect aria-label={t("dg.style.border")} value={shared(cards, (n) => n.styleAttributes?.["border"] ?? "")} onChange={(e) => style("border", e.target.value)}>
            <NativeSelectOption value="">{t("dg.border.solid")}</NativeSelectOption>
            <NativeSelectOption value="dashed">{t("dg.border.dashed")}</NativeSelectOption>
            <NativeSelectOption value="dotted">{t("dg.border.dotted")}</NativeSelectOption>
            <NativeSelectOption value="invisible">{t("dg.border.invisible")}</NativeSelectOption>
          </NativeSelect>
        </Row>
        {texts.length === cards.length && (
          <Row label={t("dg.style.align")}>
            <Segmented
              label={t("dg.style.align")}
              value={shared(texts, (n) => n.styleAttributes?.["textAlign"] ?? "")}
              onChange={(v) => style("textAlign", v)}
              choices={[
                { value: "", label: t("dg.align.left"), icon: TextAlignStart },
                { value: "center", label: t("dg.align.center"), icon: TextAlignCenter },
                { value: "right", label: t("dg.align.right"), icon: TextAlignEnd },
              ]}
            />
          </Row>
        )}
      </Section>
    </>
  );
}
