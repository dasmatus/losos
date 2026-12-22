/* The Store's scene: a row is installed from the table, and it joins the
 * apps on the box above it. Content box and timing as in scenes.tsx. */

import { useT } from "@/lib/i18n-react";
import { BEAT, E, clamp, hitPulse, hold, mix, prog } from "./motion";
import { Heading, Pill, W, type SceneProps } from "./parts";

enum Row {
  Height = 26,
}

const offered = ["Jellyfin", "Syncthing", "Home Assistant"] as const;

/** One line of a table: a name, whatever goes at its end, a hairline. */
function Line({ y, name, children }: { y: number; name: string; children?: React.ReactNode }) {
  return (
    <g>
      <text x="8" y={y + 17} fontSize="10" fontWeight="500" className="fill-ink">
        {name}
      </text>
      {children}
      <line x1="0" y1={y + Row.Height - 0.5} x2={W} y2={y + Row.Height - 0.5} className="stroke-line" />
    </g>
  );
}

function Part({ y, children }: { y: number; children: React.ReactNode }) {
  return (
    <text x="0" y={y} fontSize="11" fontWeight="600" className="fill-ink">
      {children}
    </text>
  );
}

export function AppsScene({ frame: f }: SceneProps) {
  const t = useT();
  // Beat 1 the pointer lands on the first row, beat 2 it installs, beat 5
  // the app takes its place above, and at the end of the loop it leaves.
  const over = hold(f, BEAT - 6, 3 * BEAT, 12);
  const press = hitPulse(f - 2 * BEAT, 2, 5);
  const installing = prog(f, 2 * BEAT + 4, 5 * BEAT, E.ui);
  const joined = prog(f, 5 * BEAT, 6 * BEAT, E.glide) * (1 - prog(f, 10 * BEAT + 4, 11 * BEAT, E.smooth));
  const state = clamp((joined - 0.5) * 2, 0, 1);
  const waiting = installing > 0 && f < 5 * BEAT;
  const more = 124 + joined * Row.Height;
  return (
    <>
      <Heading>{t("shell.nav.apps")}</Heading>
      <Pill cx={W - 46} cy={10} w={92} label={t("userApps.make")} />

      <Part y={44}>{t("install.installed")}</Part>
      <Line y={52} name="Notes">
        <Running y={52} />
      </Line>
      <g opacity={joined} transform={`translate(0 ${mix(8, 0, joined)})`}>
        <Line y={52 + Row.Height} name={offered[0]}>
          <g opacity={state}>
            <Running y={52 + Row.Height} />
          </g>
        </Line>
      </g>

      <Part y={more}>{t("store.recommended")}</Part>
      <rect x="0" y={more + 8} width={W} height={Row.Height} rx="4" className="fill-sunk" opacity={over} />
      {offered.map((name, i) => (
        <Line key={name} y={more + 8 + i * Row.Height} name={name}>
          <Pill
            cx={W - 44}
            cy={more + 8 + i * Row.Height + 13}
            w={78}
            label={t(i > 0 || f < 2 * BEAT ? "store.install" : waiting ? "store.installing" : joined > 0 ? "store.remove" : "store.install")}
            press={i === 0 ? press : 0}
            primary={false}
          />
        </Line>
      ))}
    </>
  );
}

function Running({ y }: { y: number }) {
  const t = useT();
  return (
    <text x={W - 8} y={y + 17} fontSize="9.5" textAnchor="end" className="fill-ok">
      {t("install.phase.running")}
    </text>
  );
}
