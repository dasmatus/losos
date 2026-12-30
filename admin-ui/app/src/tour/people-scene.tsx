/* The Users step: the owner adds Eva, and she is in the list and signs in.
 * Same rules as the other scenes (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { paneById } from "@/screens/settings/panes";
import { BEAT, E, clamp, fd, hitPulse, prog } from "./motion";
import { Face, Heading, Panel, Pill, Section, W, type SceneProps, typed } from "./parts";

/** The list of people and the form under it, in content units. */
enum List {
  Top = 42,
  Owner = 38,
  Member = 60,
}

export function PeopleScene({ frame: f }: SceneProps) {
  const t = useT();

  // Her name and a password are typed from beat 1, Add is pressed on beat 3,
  // Eva's row opens under Matus's, the dot beside her turns green on beat 6
  // as she signs in, and the end of the loop takes her row back.
  const end = 10 * BEAT;
  const press = hitPulse(f - 3 * BEAT, 2, 5);
  const arrive = prog(f, 3 * BEAT + 6, 4 * BEAT + 6, E.glide) * (1 - prog(f, end, end + 24, E.smooth));
  const online = prog(f, 6 * BEAT, 6 * BEAT + 12, E.ui) * (1 - prog(f, end - 10, end, E.ui));
  const filled = f < 3 * BEAT + 6;
  const name = filled ? typed(f, BEAT - 10, "eva", 7) : "";
  const dots = filled ? "•".repeat(clamp(fd((f - (2 * BEAT - 10)) / 3), 0, 10)) : "";
  const second = List.Top + List.Owner;
  const form = second + 20 + List.Member * arrive;

  return (
    <>
      <Heading folds>{t(paneById("users").labelKey)}</Heading>
      <Section y={36}>{t("users.list.title")}</Section>
      <Panel y={List.Top} h={List.Owner + List.Member * arrive} />
      <Someone y={List.Top} name="Matus" badge={t("users.badge.owner")} owner />
      <g opacity={clamp((arrive - 0.4) / 0.6)}>
        <line x1="1" y1={second + 0.5} x2={W - 1} y2={second + 0.5} className="stroke-hair" />
        <Someone y={second} name="Eva" badge={t("tour.scene.member")} />
        <circle cx="32" cy={second + 27} r="3.5" className="fill-surface" />
        <circle cx="32" cy={second + 27} r="2.5" className={online > 0.5 ? "fill-ok" : "fill-line"} />
        <Actions y={second + 45} labels={[t("users.action.access"), t("users.action.password"), t("users.action.remove")]} />
      </g>

      <g transform={`translate(0 ${form})`}>
        <Section y={0}>{t("users.form.title")}</Section>
        <Panel y={6} h={97} />
        <Field y={6} label={t("users.form.name")} value={name} />
        <line x1="1" y1="36.5" x2={W - 1} y2="36.5" className="stroke-hair" />
        <Field y={37} label={t("users.form.password")} value={dots} />
        <line x1="1" y1="67.5" x2={W - 1} y2="67.5" className="stroke-hair" />
        <Pill cx={W - 51} cy={85} w={70} label={t("users.form.add")} press={press} />
      </g>
    </>
  );
}

/** One person: their picture, their two names and what they are here. */
function Someone({ y, name, badge, owner = false }: { y: number; name: string; badge: string; owner?: boolean }) {
  const w = badge.length * 5 + 18;
  return (
    <>
      <Face cx={25} cy={y + 19} r={10.5} initial={name.slice(0, 1)} tone={owner ? "accent" : "warn"} />
      <text x="44" y={y + 17} fontSize="10" fontWeight="600" className="fill-ink">
        {name}
      </text>
      <text x="44" y={y + 28.5} fontSize="8.5" className="fill-muted">
        {name.toLowerCase()}
      </text>
      <rect x={W - 14 - w} y={y + 10} width={w} height="17" rx="8.5" className={owner ? "fill-accent-wash" : "fill-sunk"} />
      <text x={W - 14 - w / 2} y={y + 21.7} fontSize="9" textAnchor="middle" className={owner ? "fill-accent" : "fill-ink"}>
        {badge}
      </text>
    </>
  );
}

/** The buttons under a person, against the card's right edge. */
function Actions({ y, labels }: { y: number; labels: readonly string[] }) {
  const widths = labels.map((label) => label.length * 4.9 + 18);
  return labels.map((label, i) => {
    const after = widths.slice(i + 1).reduce((sum, w) => sum + w + 6, 0);
    const w = widths[i] ?? 0;
    return <Pill key={label} cx={W - 14 - after - w / 2} cy={y} w={w} label={label} primary={false} />;
  });
}

/** A row of the form: what is asked, and the box it is typed in. */
function Field({ y, label, value }: { y: number; label: string; value: string }) {
  return (
    <>
      <text x="16" y={y + 19} fontSize="10" className="fill-ink">
        {label}
      </text>
      <rect x={W - 175.5} y={y + 5.5} width="160" height="20" rx="5" className="fill-surface stroke-line" />
      <text x={W - 167} y={y + 19} fontSize="9.5" className="fill-ink">
        {value}
      </text>
    </>
  );
}
