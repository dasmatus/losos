/* The Build with AI step: a sentence becomes a widget, written, checked and
 * fixed. Same rules as the other scenes (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { Alert, CircleCheck, Sparkles } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, fd, hitPulse, mix, prog } from "./motion";
import { Caption, Heading, Panel, Pill, W, type SceneProps, typed } from "./parts";

export function BuilderScene({ frame: f }: SceneProps) {
  const t = useT();
  const prompt = t("tour.scene.prompt");

  // The sentence is typed over the first two beats and sent on beat 3; the
  // steps arrive one a beat, the widget draws itself on beat 7, a to-do is
  // ticked on beat 8, and the end of the loop clears it all. The steps are
  // what Build with AI does on this box: one file, checked, one fix.
  const fade = 1 - prog(f, 11 * BEAT, 11 * BEAT + 24, E.smooth);
  const text = typed(f, 10, prompt, 2);
  const send = hitPulse(f - 3 * BEAT, 2, 5);
  const caret = f < 3 * BEAT && fd(f / 16) % 2 === 0;
  const steps = [
    { label: t("tour.scene.stepWrite", { file: "index.html" }), at: 3 * BEAT + 20 },
    { label: t("tour.scene.stepCheck"), at: 4 * BEAT + 20, warn: true },
    { label: t("tour.scene.stepFix"), at: 5 * BEAT + 20 },
  ];
  const app = prog(f, 6 * BEAT + 10, 7 * BEAT + 4, E.out);
  const tick = prog(f, 8 * BEAT, 8 * BEAT + 10, E.ui);
  const spin = (f * 6) % 360;

  const preview = { x: 248, y: 104, w: 212, h: 150 };
  const todos = [t("tour.scene.todo1"), t("tour.scene.todo2"), t("tour.scene.todo3")];

  return (
    <>
      <Heading>{t("look.editor.title")}</Heading>
      <Tabs labels={[t("look.editor.tab.write"), t("look.editor.tab.help"), t("look.editor.tab.ai")]} />
      <Caption y={34}>{t("tour.scene.builderOnBox")}</Caption>

      {/* The sentence, and its send button. */}
      <Panel y={42} h={46} />
      <g className="text-accent">
        <Glyph icon={Sparkles} x={12} y={57} size={14} />
      </g>
      <text x="34" y="68.5" fontSize="10" className="fill-ink" opacity={f < 11 * BEAT ? 1 : fade}>
        {text}
        <tspan className="fill-ink" opacity={caret ? 1 : 0}>
          |
        </tspan>
      </text>
      <Pill cx={W - 40} cy={65} w={56} label={t("tour.scene.build")} press={send} />

      {/* What the builder did, one line a beat. */}
      <Panel y={104} w={236} h={150} />
      {steps.map((step, i) => {
        const o = prog(f, step.at, step.at + 14, E.out) * fade;
        const done = f > step.at + 18 || step.warn === true;
        const y = 116 + i * 30;
        return (
          <g key={i} opacity={o}>
            {done ? (
              <g className={step.warn === true ? "text-warn" : "text-ok"}>
                <Glyph icon={step.warn === true ? Alert : CircleCheck} x={12} y={y + 3} size={13} />
              </g>
            ) : (
              <circle cx="18.5" cy={y + 9.5} r="5" fill="none" strokeWidth="1.4" strokeDasharray="20 12" className="stroke-accent" transform={`rotate(${spin} 18.5 ${y + 9.5})`} />
            )}
            <text x="32" y={y + 13} fontSize="9.5" className="fill-ink">
              {step.label}
            </text>
          </g>
        );
      })}

      {/* The widget, in its own frame on the page. */}
      <Panel x={preview.x} y={preview.y} w={preview.w} h={preview.h} sunk />
      <g opacity={app * fade} transform={`translate(0 ${mix(6, 0, app)})`}>
        <rect x={preview.x + 10.5} y={preview.y + 10.5} width={preview.w - 21} height={preview.h - 21} rx="5" className="fill-surface stroke-line" />
        <text x={preview.x + 22} y={preview.y + 32} fontSize="10.5" fontWeight="600" className="fill-ink">
          {t("tour.scene.appTitle")}
        </text>
        {todos.map((todo, i) => {
          const y = preview.y + 46 + i * 24;
          const checked = i === 2 ? 1 : i === 0 ? tick : 0;
          return (
            <g key={todo}>
              <rect x={preview.x + 22.5} y={y + 0.5} width="11" height="11" rx="3" className="fill-surface stroke-line" />
              <rect x={preview.x + 22} y={y} width="12" height="12" rx="3" className="fill-accent" opacity={checked} />
              <path
                d={`M ${preview.x + 25} ${y + 6} l 2.4 2.4 l 4.4 -4.8`}
                fill="none"
                strokeWidth="1.5"
                strokeLinecap="round"
                strokeLinejoin="round"
                className="stroke-surface"
                opacity={checked}
              />
              <text x={preview.x + 42} y={y + 9.5} fontSize="9.5" className={checked > 0.5 ? "fill-muted" : "fill-ink"}>
                {todo}
              </text>
            </g>
          );
        })}
      </g>
    </>
  );
}

/** The editor's tabs, the last one open, against the right edge. */
function Tabs({ labels }: { labels: readonly string[] }) {
  const widths = labels.map((label) => label.length * 4.7 + 16);
  const left = W - widths.reduce((sum, w) => sum + w, 0) - 2;
  return (
    <>
      <rect x={left - 2} y="0" width={W - left + 2} height="20" rx="6" className="fill-sunk" />
      {labels.map((label, i) => {
        const x = left + widths.slice(0, i).reduce((sum, w) => sum + w, 0);
        const w = widths[i] ?? 0;
        return (
          <g key={label}>
            {i === labels.length - 1 && <rect x={x} y="2" width={w} height="16" rx="4.5" className="fill-surface" />}
            <text x={x + w / 2} y="13" fontSize="8.5" textAnchor="middle" className="fill-ink">
              {label}
            </text>
          </g>
        );
      })}
    </>
  );
}
