/* The Repos step: a push lands in a repository, and the issue it closes
 * moves across the board beside it.
 *
 * Same rules as the other scenes (overview-scene.tsx): a pure function of its frame
 * on the 120 BPM grid, drawn in the 460 by 304 content box, every word
 * from the catalogue. The repository and the people are the same box the
 * other steps show: mattbox, with Matus and Eva. */

import { useT } from "@/lib/i18n-react";
import { ArrowDown, CircleCheck } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, mix, prog } from "./motion";
import { AddButton, Face, Panel, W, type SceneProps } from "./parts";

/** The two halves of the picture: the repository on the left, the board on the right. */
enum Layout {
  RepoWidth = 248,
  BoardX = 262,
  Top = 32,
  Row = 30,
}

export function ReposScene({ frame: f }: SceneProps) {
  const t = useT();

  // Beat 1 the push lands as a new commit on top; beat 3 its issue leaves
  // To do and settles in Done, ticked; the end of the loop takes both back.
  const end = 10 * BEAT;
  const arrive = prog(f, BEAT, BEAT + 24, E.out) * (1 - prog(f, end, end + 20, E.smooth));
  const move = prog(f, 3 * BEAT, 4 * BEAT, E.glide) * (1 - prog(f, end + 10, end + 34, E.glide));
  const tick = prog(f, 4 * BEAT, 4 * BEAT + 12, E.ui) * (1 - prog(f, end, end + 12, E.ui));

  const commits = [
    { message: t("tour.scene.commitPosters"), sha: "4c1e9a2", who: "E" },
    { message: t("tour.scene.commitStart"), sha: "b07d3f1", who: "M" },
  ];
  const fresh = { message: t("tour.scene.commitHall"), sha: "9f2a6d0", who: "M" };
  // Two columns, with a gap of 8 beside and between them.
  const column = (W - Layout.BoardX - 24) / 2;
  const card = { y: Layout.Top + 52, h: 40 };
  const cardX = mix(Layout.BoardX + 8, Layout.BoardX + column + 16, move);

  const row = (c: { message: string; sha: string; who: string }, y: number) => (
    <g key={c.sha}>
      <Face cx={12} cy={y + 15} r={7} initial={c.who} tone={c.who === "M" ? "accent" : "warn"} />
      <text x="26" y={y + 18} fontSize="9" className="fill-ink">
        {c.message}
      </text>
      <text x={Layout.RepoWidth - 6} y={y + 18} fontSize="7.5" textAnchor="end" className="fill-muted font-mono">
        {c.sha}
      </text>
      <line x1="0" y1={y + Layout.Row - 0.5} x2={Layout.RepoWidth} y2={y + Layout.Row - 0.5} className="stroke-hair" />
    </g>
  );

  return (
    <>
      <text x="0" y="14" fontSize="14" className="fill-muted">
        matus /{" "}
        <tspan fontWeight="600" className="fill-ink">
          band
        </tspan>
      </text>
      <AddButton label={t("home.desk.boards.new")} />

      {/* The repository: its branch, then its newest commits. */}
      <rect x="0.5" y={Layout.Top + 4.5} width="56" height="20" rx="5" className="fill-surface stroke-line" />
      <text x="9" y={Layout.Top + 18} fontSize="9.5" className="fill-ink">
        main
      </text>
      <g className="text-ink">
        <Glyph icon={ArrowDown} x={41} y={Layout.Top + 10} size={8.5} />
      </g>
      <text x="68" y={Layout.Top + 18} fontSize="9.5" fontWeight="600" className="fill-ink">
        {t("git.nav.commits")}
      </text>
      <line x1="0" y1={Layout.Top + 33.5} x2={Layout.RepoWidth} y2={Layout.Top + 33.5} className="stroke-line" />
      <rect x="1" y={Layout.Top + 35} width={Layout.RepoWidth - 2} height={Layout.Row - 1} rx="4" className="fill-accent-wash" opacity={arrive * (1 - prog(f, 3 * BEAT, 4 * BEAT, E.smooth))} />
      <g opacity={arrive} transform={`translate(0 ${mix(-8, 0, arrive)})`}>
        {row(fresh, Layout.Top + 35)}
      </g>
      {commits.map((c, i) => row(c, Layout.Top + 35 + (i + arrive) * Layout.Row))}

      {/* The board: To do and Done, and the issue the push closed. */}
      <Panel x={Layout.BoardX} y={Layout.Top} w={W - Layout.BoardX} h={196} sunk />
      {[t("tour.scene.todo"), t("tour.scene.done")].map((name, i) => (
        <text key={name} x={Layout.BoardX + 10 + i * (column + 8)} y={Layout.Top + 21} fontSize="9" fontWeight="600" className="fill-ink">
          {name}
        </text>
      ))}
      <rect x={Layout.BoardX + 8.5} y={card.y + 50.5} width={column - 1} height={card.h - 1} rx="5" className="fill-surface stroke-line" />
      <text x={Layout.BoardX + 16} y={card.y + 74} fontSize="8.5" className="fill-ink">
        {t("tour.scene.todo2")}
      </text>
      <g transform={`translate(${cardX} ${card.y})`}>
        <rect x="0.5" y="0.5" width={column - 1} height={card.h - 1} rx="5" className="fill-surface stroke-line" />
        <text x="8" y="17" fontSize="8.5" className="fill-ink">
          {t("tour.scene.todo1")}
        </text>
        <text x="8" y="31" fontSize="8" className="fill-muted font-mono">
          BAND-3
        </text>
        <g className="text-ok" opacity={tick}>
          <Glyph icon={CircleCheck} x={column - 20} y={22} size={11} />
        </g>
      </g>
    </>
  );
}
