/* The Overview's four cards in the tour's miniature, as the page's own
 * (home/desk-card.tsx) in two columns: the recent files, a quick message,
 * the open pull requests and what is assigned to this person. */

import { useT } from "@/lib/i18n-react";
import type { IconComponent } from "@/lib/icon";
import { ArrowDown, Clock, Columns3, File, GitPullRequest, MessageSquare, Send } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { IconTile, More, Panel, W } from "./parts";

/** The two columns and rows the cards stand in, in content units. */
export enum Desk {
  Column = 224,
  Right = 236,
  First = 42,
  FirstHeight = 80,
  Second = 164,
  Pad = 11,
  /** The letters a card's title and its link have room for: past that, the arrow alone. */
  Letters = 34,
}

/** The page's first words: the greeting, and the question under it. */
export function Greeting({ name }: { name: string }) {
  const t = useT();
  return (
    <>
      <text x="0" y="13" fontSize="15" fontWeight="600" className="fill-ink">
        {t("home.greeting.afternoon.named", { name })}
      </text>
      <text x="0" y="29" fontSize="10" className="fill-ink">
        {t("home.greeting.question")}
      </text>
    </>
  );
}

function Card({ x, y, h, icon, title, press = 0, children }: { x: number; y: number; h: number; icon: IconComponent; title: string; press?: number; children: React.ReactNode }) {
  const t = useT();
  const more = t("home.desk.seeAll");
  return (
    <g transform={`translate(${x} ${y})`}>
      <Panel y={0} w={Desk.Column} h={h} />
      <IconTile icon={icon} x={Desk.Pad} y={9} size={15} />
      <text x="33" y="20" fontSize="10" fontWeight="600" className="fill-ink">
        {title}
      </text>
      <More x={Desk.Column - Desk.Pad} y={20} label={title.length + more.length > Desk.Letters ? "" : more} press={press} />
      {children}
    </g>
  );
}

/** A card's line: an icon, a name and, at the end, a figure or a state. */
function Line({ y, icon, name, side }: { y: number; icon: IconComponent; name: React.ReactNode; side: string }) {
  return (
    <>
      <g className="text-muted">
        <Glyph icon={icon} x={13} y={y - 8} size={10} />
      </g>
      <text x="29" y={y} fontSize="9" className="fill-ink">
        {name}
      </text>
      <text x={Desk.Column - Desk.Pad} y={y} fontSize="8" textAnchor="end" className="fill-muted font-mono">
        {side}
      </text>
    </>
  );
}

export function RecentFilesCard({ focus, press }: { focus: number; press: number }) {
  const t = useT();
  return (
    <>
      <Card x={0} y={Desk.First} h={Desk.FirstHeight} icon={Clock} title={t("home.desk.files.title")} press={press}>
        <Line y={45} icon={File} name="Plans.md" side="12:54" />
        <Line y={64} icon={File} name="Budget.sheetx" side="11:54" />
      </Card>
      <rect x="-2.5" y={Desk.First - 2.5} width={Desk.Column + 5} height={Desk.FirstHeight + 5} rx="10" fill="none" strokeWidth="1.5" className="stroke-accent" opacity={focus} />
    </>
  );
}

export function MessageCard({ to }: { to: string }) {
  const t = useT();
  const right = Desk.Column - Desk.Pad;
  return (
    <Card x={Desk.Right} y={Desk.First} h={114} icon={MessageSquare} title={t("home.desk.message.title")}>
      <rect x="11.5" y="30.5" width={right - 12} height="17" rx="4" className="fill-surface stroke-line" />
      <text x="18" y="42.5" fontSize="9" className="fill-ink">
        {to}
      </text>
      <g className="text-ink">
        <Glyph icon={ArrowDown} x={right - 15} y={35} size={8.5} />
      </g>
      <rect x="11.5" y="52.5" width={right - 12} height="31" rx="4" className="fill-surface stroke-line" />
      <text x="18" y="64.5" fontSize="9" className="fill-faint">
        {t("home.desk.message.placeholder")}
      </text>
      <rect x={right - 64} y="88" width="64" height="18" rx="5" className="fill-accent" />
      <g className="text-surface">
        <Glyph icon={Send} x={right - 58} y={92.5} size={9} />
      </g>
      <text x={right - 26} y="100" fontSize="9" textAnchor="middle" className="fill-surface">
        {t("home.desk.message.send")}
      </text>
    </Card>
  );
}

export function PullsCard() {
  const t = useT();
  return (
    <Card x={0} y={Desk.First + Desk.FirstHeight + 8} h={58} icon={GitPullRequest} title={t("home.desk.repos.title")}>
      <Line
        y={45}
        icon={GitPullRequest}
        name={
          <>
            <tspan fontWeight="600">band</tspan> · {t("tour.scene.commitPosters")}
          </>
        }
        side={t("home.desk.repos.open", { count: 1 })}
      />
    </Card>
  );
}

export function AssignedCard() {
  const t = useT();
  const state = t("tracker.category.started");
  return (
    <Card x={Desk.Right} y={Desk.Second} h={84} icon={Columns3} title={t("home.desk.boards.title")}>
      <circle cx="14.5" cy="39.5" r="2.5" className="fill-accent" />
      <text x="22" y="42.5" fontSize="8.5" fontWeight="600" className="fill-ink">
        {t("tour.scene.roomBand")}
      </text>
      {[t("tour.scene.todo1"), t("tour.scene.todo3")].map((issue, i) => (
        <g key={issue}>
          <circle cx="17" cy={55 + i * 17} r="2.2" className="fill-warn" />
          <text x="29" y={58 + i * 17} fontSize="9" className="fill-ink">
            {issue}
          </text>
          <text x={W - Desk.Right - Desk.Pad} y={58 + i * 17} fontSize="8" textAnchor="end" className="fill-muted font-mono">
            {state}
          </text>
        </g>
      ))}
    </Card>
  );
}
