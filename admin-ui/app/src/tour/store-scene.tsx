/* The Store's scene: a service is installed from the table, and it joins
 * the apps on the box above it. Same rules as the other scenes
 * (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { ArrowDown, ArrowUpRight } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, clamp, hitPulse, hold, mix, prog } from "./motion";
import { AddButton, Heading, Panel, Pill, W, type SceneProps } from "./parts";

/** The tables' rows and columns, in content units. */
enum Table {
  Row = 25,
  Head = 17,
  Second = 160,
}

/** The services the Store offers this box, with who publishes each. */
function offered(): readonly { name: string; publisher: string }[] {
  return [
    { name: "Jellyfin", publisher: "Jellyfin" },
    { name: "MariaDB", publisher: "Docker Official Images" },
    { name: "PostgreSQL", publisher: "Docker Official Images" },
  ];
}

/** One line of a table: a name, its second column, whatever goes at its end, a hairline. */
function Line({ y, name, children }: { y: number; name: string; children?: React.ReactNode }) {
  return (
    <g>
      <text x="8" y={y + 16} fontSize="9.5" fontWeight="500" className="fill-ink">
        {name}
      </text>
      {children}
      <line x1="0" y1={y + Table.Row - 0.5} x2={W} y2={y + Table.Row - 0.5} className="stroke-hair" />
    </g>
  );
}

/** A part of the page: its title and its table's column names. */
function Part({ y, title, second }: { y: number; title: string; second: string }) {
  const t = useT();
  return (
    <>
      <text x="0" y={y} fontSize="11" fontWeight="600" className="fill-ink">
        {title}
      </text>
      <text x="8" y={y + 16} fontSize="8.5" className="fill-muted">
        {t("store.col.name")}
      </text>
      <text x={Table.Second} y={y + 16} fontSize="8.5" className="fill-muted">
        {second}
      </text>
      <line x1="0" y1={y + 22.5} x2={W} y2={y + 22.5} className="stroke-line" />
    </>
  );
}

export function AppsScene({ frame: f }: SceneProps) {
  const t = useT();
  const services = offered();
  // Beat 1 the pointer lands on the first row, beat 2 it installs, beat 5
  // the app takes its place above, and at the end of the loop it leaves.
  const over = hold(f, BEAT - 6, 3 * BEAT, 12);
  const press = hitPulse(f - 2 * BEAT, 2, 5);
  const joined = prog(f, 5 * BEAT, 6 * BEAT, E.glide) * (1 - prog(f, 10 * BEAT + 4, 11 * BEAT, E.smooth));
  const state = clamp((joined - 0.5) * 2, 0, 1);
  const waiting = f >= 2 * BEAT + 4 && f < 5 * BEAT;
  const first = 40 + 23;
  const more = first + Table.Row + 22 + joined * Table.Row;
  const label = waiting ? "store.installing" : joined > 0 ? "store.remove" : "store.install";
  return (
    <>
      <Heading>{t("shell.nav.apps")}</Heading>
      <AddButton label={t("userApps.make")} />

      <Part y={40} title={t("install.installed")} second={t("store.col.state")} />
      <Line y={first} name="Redis">
        <Running y={first} />
      </Line>
      <g opacity={joined} transform={`translate(0 ${mix(8, 0, joined)})`}>
        <Line y={first + Table.Row} name="Jellyfin">
          <g opacity={state}>
            <Running y={first + Table.Row} />
          </g>
        </Line>
      </g>

      <Part y={more} title={t("store.recommended")} second={t("store.col.publisher")} />
      <text x={W - 8} y={more} fontSize="8.5" textAnchor="end" className="fill-ink">
        {t("store.viewAll")}
      </text>
      <rect x="0" y={more + 23} width={W} height={Table.Row - 1} rx="4" className="fill-sunk" opacity={over} />
      {services.map(({ name, publisher }, i) => {
        const y = more + 23 + i * Table.Row;
        return (
          <Line key={name} y={y} name={name}>
            <text x={Table.Second} y={y + 16} fontSize="9" className="fill-muted">
              {publisher}
            </text>
            <Pill cx={W - 44} cy={y + 12} w={82} label={t(i === 0 ? label : "store.install")} press={i === 0 ? press : 0} primary={false} />
          </Line>
        );
      })}

      <text x="0" y={more + 122} fontSize="11" fontWeight="600" className="fill-ink">
        {t("store.settings")}
      </text>
      <Panel y={more + 130} h={27} />
      <text x="12" y={more + 147} fontSize="9.5" fontWeight="500" className="fill-ink">
        LosOS Cloud
      </text>
      <g className="text-muted">
        <Glyph icon={ArrowDown} x={W - 22} y={more + 139} size={9} />
      </g>
    </>
  );
}

/** An installed app's state, and the link that opens it. */
function Running({ y }: { y: number }) {
  const t = useT();
  return (
    <>
      <circle cx={Table.Second + 3} cy={y + 12.5} r="2.5" className="fill-ok" />
      <text x={Table.Second + 11} y={y + 16} fontSize="9" className="fill-ink">
        {t("install.phase.running")}
      </text>
      <text x={W - 22} y={y + 16} fontSize="9" textAnchor="end" className="fill-ink">
        {t("install.open")}
      </text>
      <g className="text-ink">
        <Glyph icon={ArrowUpRight} x={W - 18} y={y + 8} size={9} />
      </g>
    </>
  );
}
