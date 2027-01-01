/* The Chat step's input bar (chat-scene.tsx): "@" opens the people in the
 * room, Tomas is picked, and the rest of the answer is typed and sent. */

import { useT } from "@/lib/i18n-react";
import { Cloud, FaceSmile, Mic, Paperclip, Send } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, fd, hitPulse, hold, mix, prog } from "./motion";
import { Face, W, typed } from "./parts";

/** The text field between the bar's icons, in content units. */
enum Field {
  Left = 44,
  Right = 412,
}

export function ChatComposer({ frame: f, room, y }: { frame: number; room: string; y: number }) {
  const t = useT();

  // Beat 1 "@" opens the picker, beat 2 Tomas is picked, the rest of the
  // answer is typed and sent on beat 4.5.
  const typing = f >= BEAT && f < 4 * BEAT + 15;
  const at = typing && f < 2 * BEAT;
  const chip = typing && f >= 2 * BEAT;
  const words = typing ? typed(f, 2 * BEAT + 10, t("tour.scene.draft"), 3) : "";
  const press = hitPulse(f - (4 * BEAT + 10), 2, 5);
  const caret = fd(f / 16) % 2 === 0;

  return (
    <>
      <line x1="-3" y1={y + 0.5} x2={W + 3} y2={y + 0.5} className="stroke-hair" />
      <g className="text-ink">
        <Glyph icon={Paperclip} x={7} y={y + 14} size={12} />
        <Glyph icon={Cloud} x={26} y={y + 14} size={12} />
        <Glyph icon={FaceSmile} x={Field.Right + 9} y={y + 14} size={12} />
      </g>
      <g className={typing ? "text-accent" : "text-ink"} transform={`translate(${Field.Right + 35} ${y + 20}) scale(${1 - 0.15 * press})`}>
        <Glyph icon={typing ? Send : Mic} x={-6} y={-6} size={12} />
      </g>
      <rect x={Field.Left + 0.5} y={y + 7.5} width={Field.Right - Field.Left - 1} height="25" rx="5" className="fill-surface stroke-line" />
      <text x={Field.Left + 10} y={y + 23.5} fontSize="10" className={typing ? "fill-ink" : "fill-faint"}>
        {!typing && t("chat.composer.placeholder", { room })}
        {at && <tspan className="fill-accent">@</tspan>}
        {chip && <tspan className="fill-accent">@Tomas </tspan>}
        {words}
        <tspan className="fill-ink" opacity={caret && typing ? 1 : 0}>
          |
        </tspan>
      </text>
      <Picker frame={f} bottom={y + 3} />
    </>
  );
}

/** The people "@" offers: everyone in this room, the first one picked. */
function Picker({ frame: f, bottom }: { frame: number; bottom: number }) {
  const open = hold(f, BEAT, 2 * BEAT, 10, E.ui);
  const pick = prog(f, BEAT + 15, BEAT + 25, E.ui);
  return (
    <g opacity={open} transform={`translate(${Field.Left} ${bottom - 64 + mix(6, 0, open)})`}>
      <rect x="0.5" y="0.5" width="150" height="61" rx="6" className="fill-surface stroke-line" />
      <rect x="4" y="4" width="143" height="26" rx="4" className="fill-sunk" opacity={pick} />
      {["Tomas", "Eva"].map((name, i) => (
        <g key={name}>
          <Face cx={18} cy={17 + i * 27} r={7} initial={name.slice(0, 1)} tone={i === 0 ? "ink" : "warn"} />
          <text x="32" y={20.5 + i * 27} fontSize="9.5" className="fill-ink">
            {name}
          </text>
        </g>
      ))}
    </g>
  );
}
