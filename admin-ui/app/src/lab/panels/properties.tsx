/* The properties panel on the right, as in Figma: with nothing picked, the
 * diagram itself; with cards, their frame, fill and look and how they are
 * arranged; with arrows, their stroke; for a machine on the mesh, what it
 * is doing and the way to the Machines pane. */

import { Input } from "@/components/ui/input";
import { StatusDot } from "@/components/ui/badge";
import { useT } from "@/lib/i18n-react";
import { machineOf, replicaTone } from "../canvas/machines";
import type { CardNode } from "../core";
import { ops } from "../ops";
import { useDiagram } from "../store";
import { ArrangeProps } from "./arrange-props";
import { ArrowProps } from "./arrow-props";
import { CardProps } from "./card-props";
import { Section } from "./fields";

function DiagramProps() {
  const s = useDiagram();
  const t = useT();
  return (
    <Section title={t("dg.props.diagram")} testId="props-diagram">
      <Input
        key={s.snap.name}
        aria-label={t("dg.props.name")}
        defaultValue={s.snap.name}
        placeholder={t("dg.props.untitled")}
        onBlur={(e) => e.target.value.trim() !== s.snap.name && ops().files.rename(e.target.value.trim())}
        onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()}
        data-testid="diagram-name"
      />
      <p className="text-[12px] text-ink tabular-nums">{t("dg.props.counts", { cards: s.snap.nodes.length, arrows: s.snap.edges.length })}</p>
    </Section>
  );
}

function MachineProps({ n }: { n: CardNode }) {
  const s = useDiagram();
  const t = useT();
  const m = machineOf(n.losos);
  const ready = s.machines.state === "ready" ? s.machines : null;
  const info = ready && m?.order ? ready.machines.find((x) => x.order === m.order) : undefined;
  return (
    <Section title={t("dg.props.machine")}>
      {info?.replicas.map((r) => (
        <p key={r.name} className="flex items-center gap-2 text-[12px] text-ink">
          <StatusDot state={replicaTone(r.status)} />
          {r.name}
        </p>
      ))}
      <a className="text-[12.5px] font-medium text-accent hover:underline" href="/machines">
        {t("dg.machine.open")}
      </a>
    </Section>
  );
}

export function Properties() {
  const s = useDiagram();
  const t = useT();
  const sel = s.ui.sel;
  const cards = s.snap.nodes.filter((n) => sel.nodes.includes(n.id));
  const arrows = s.snap.edges.filter((e) => sel.edges.includes(e.id));
  const one = cards.length === 1 ? cards[0] : undefined;
  return (
    <aside aria-label={t("dg.props.title")} className="flex min-h-0 flex-1 flex-col overflow-y-auto" data-testid="properties">
      {cards.length === 0 && arrows.length === 0 && <DiagramProps />}
      {cards.length > 0 && <CardProps cards={cards} sel={sel} />}
      {one && machineOf(one.losos) && <MachineProps n={one} />}
      {cards.length > 0 && <ArrangeProps cards={cards} />}
      {arrows.length > 0 && <ArrowProps arrows={arrows} />}
    </aside>
  );
}
