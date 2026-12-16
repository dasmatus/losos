/* Arranging the picked cards: lining them up and spreading them out
 * (two or more), stacking them in front or behind, grouping them, and for
 * one group, taking it apart. */

import { useT } from "@/lib/i18n-react";
import {
  AlignCenterHorizontal,
  AlignCenterVertical,
  AlignEndVertical,
  AlignHorizontalDistributeCenter,
  AlignLeftIcon,
  AlignRightIcon,
  AlignStartVertical,
  AlignVerticalDistributeCenter,
  LayersArrowDown,
  LayersArrowUp,
  Group,
  Ungroup,
} from "@keyline-icons/react";
import type { CardNode } from "../core";
import { ops } from "../ops";
import { Section } from "./fields";
import { ToolButton } from "./tool-button";

export function ArrangeProps({ cards }: { cards: CardNode[] }) {
  const t = useT();
  const ids = cards.map((n) => n.id);
  const a = ops().arrange;
  const groups = cards.filter((n) => n.type === "group");
  return (
    <Section title={t("dg.props.arrange")} testId="props-arrange">
      {ids.length > 1 && (
        <div className="flex flex-wrap gap-0.5" role="group" aria-label={t("dg.props.align")}>
          <ToolButton icon={AlignLeftIcon} label={t("dg.align.lefts")} onClick={() => a.align(ids, "left")} testId="align-left" />
          <ToolButton icon={AlignCenterHorizontal} label={t("dg.align.centres")} onClick={() => a.align(ids, "center")} />
          <ToolButton icon={AlignRightIcon} label={t("dg.align.rights")} onClick={() => a.align(ids, "right")} />
          <ToolButton icon={AlignStartVertical} label={t("dg.align.tops")} onClick={() => a.align(ids, "top")} testId="align-top" />
          <ToolButton icon={AlignCenterVertical} label={t("dg.align.middles")} onClick={() => a.align(ids, "middle")} />
          <ToolButton icon={AlignEndVertical} label={t("dg.align.bottoms")} onClick={() => a.align(ids, "bottom")} />
          {ids.length > 2 && (
            <>
              <ToolButton icon={AlignHorizontalDistributeCenter} label={t("dg.align.spreadH")} onClick={() => a.align(ids, "horizontal")} />
              <ToolButton icon={AlignVerticalDistributeCenter} label={t("dg.align.spreadV")} onClick={() => a.align(ids, "vertical")} />
            </>
          )}
        </div>
      )}
      <div className="flex flex-wrap gap-0.5">
        <ToolButton icon={LayersArrowUp} label={t("dg.stack.front")} onClick={() => a.stack(ids, "front")} testId="to-front" />
        <ToolButton icon={LayersArrowDown} label={t("dg.stack.back")} onClick={() => a.stack(ids, "back")} />
        <ToolButton icon={Group} label={t("dg.props.group")} keys="Ctrl G" onClick={() => a.group(ids)} testId="group" />
        {groups.length > 0 && <ToolButton icon={Ungroup} label={t("dg.props.ungroup")} keys="Ctrl Shift G" onClick={() => a.ungroup(groups.map((g) => g.id))} testId="ungroup" />}
      </div>
    </Section>
  );
}
