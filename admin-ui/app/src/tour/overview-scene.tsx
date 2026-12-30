/* The Overview's scene: the greeting, the four cards under it and the
 * board, and the recent files opening into LosOS Cloud and folding back.
 *
 * Like every scene, a pure function of its frame: frame 0 is also the last
 * frame plus one. Timing is on a 120 BPM grid at 60 fps (motion.ts), a
 * beat is 30 frames, and it draws in the content box of mini-page.tsx, 460
 * by 304, with nothing but SVG attributes and palette classes. The cards
 * themselves are overview-cards.tsx, the app they open files-window.tsx. */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { Plus } from "@keyline-icons/react";
import { FilesWindow } from "./files-window";
import { Glyph } from "./glyph";
import { BEAT, E, hitPulse, hold, prog } from "./motion";
import { AssignedCard, Greeting, MessageCard, PullsCard, RecentFilesCard } from "./overview-cards";
import { W, type SceneProps } from "./parts";

/** Who the miniature is signed in as, for the greeting. */
export const Person = React.createContext("Matus");

export function OverviewScene({ frame: f }: SceneProps) {
  const t = useT();
  const name = React.useContext(Person);

  // Beat 1 the pointer lands on the recent files, beat 2 See all is pressed,
  // then LosOS Cloud grows out of the card, holds, and folds back in.
  const focus = hold(f, BEAT - 6, 10 * BEAT, 14, E.ui);
  const press = hitPulse(f - 2 * BEAT, 2, 5);
  const grow = prog(f, 2 * BEAT + 4, 3 * BEAT + 22, E.inOut) * (1 - prog(f, 8 * BEAT - 4, 9 * BEAT + 26, E.inOut));

  return (
    <>
      <Greeting name={name} />
      <RecentFilesCard focus={focus * (1 - grow)} press={press} />
      <MessageCard to={name === "Matus" ? "Eva" : "Matus"} />
      <PullsCard />
      <AssignedCard />

      <text x="0" y="271" fontSize="11" fontWeight="600" className="fill-ink">
        {t("widgets.board.heading")}
      </text>
      <rect x={W - 109.5} y="256.5" width="109" height="21" rx="5" className="fill-surface stroke-line" />
      <g className="text-ink">
        <Glyph icon={Plus} x={W - 103} y={262} size={10} />
      </g>
      <text x={W - 47} y="270.5" fontSize="9" textAnchor="middle" className="fill-ink">
        {t("widgets.board.add")}
      </text>
      {/* The empty board, running off the bottom edge as the page does. */}
      <rect x="0.5" y="286.5" width={W - 1} height="80" rx="8" fill="none" strokeDasharray="3 3" className="stroke-line" />

      <FilesWindow frame={f} grow={grow} />
    </>
  );
}
