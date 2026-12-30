/* The Chat step: a question comes in, @ names someone in the answer, and a
 * call starts. The conversation fills the page and every message is a row
 * with its writer's picture, as in LosOS Chat. Same rules as the other
 * scenes (overview-scene.tsx); the input bar is chat-composer.tsx. */

import { useT } from "@/lib/i18n-react";
import { Lock, Settings, UserPlus, Video } from "@keyline-icons/react";
import { ChatComposer } from "./chat-composer";
import { Glyph } from "./glyph";
import { BEAT, E, hitPulse, mix, prog } from "./motion";
import { Face, Panel, W, type SceneProps } from "./parts";

/** The conversation's frame, which reaches almost to the page's edges. */
enum Room {
  Top = -20,
  Height = 340,
  Head = 34,
}

export function ChatScene({ frame: f }: SceneProps) {
  const t = useT();
  const draft = t("tour.scene.draft");

  // The answer is typed and sent on beat 4.5 (chat-composer.tsx); beat 6.5
  // the call starts and holds, and the end of the loop takes it all back.
  const end = 11 * BEAT;
  const fade = 1 - prog(f, end, end + 24, E.smooth);
  const sent = prog(f, 4 * BEAT + 15, 5 * BEAT + 5, E.out) * fade;
  const ring = hitPulse(f - 6 * BEAT, 2, 8) + hitPulse(f - (6 * BEAT + 15), 2, 8);
  const call = prog(f, 6 * BEAT + 20, 7 * BEAT + 16, E.glide) * fade;
  const band = t("tour.scene.roomBand");
  const line = Room.Top + Room.Head;

  return (
    <>
      <Panel x={-4} y={Room.Top} w={W + 8} h={Room.Height} />

      {/* The band's room, end-to-end encrypted, and its buttons. */}
      <Face cx={18} cy={Room.Top + 17} r={9} initial={band.slice(0, 1)} tone="ink" />
      <text x="34" y={Room.Top + 21} fontSize="11" fontWeight="600" className="fill-ink">
        {band}
      </text>
      <g className="text-ok">
        <Glyph icon={Lock} x={40 + band.length * 6.2} y={Room.Top + 12} size={10} />
      </g>
      <g transform={`translate(${W - 58} ${Room.Top + 17}) scale(${1 + 0.18 * ring}) translate(-6 -6)`} className={call > 0.01 || ring > 0.01 ? "text-accent" : "text-ink"}>
        <Glyph icon={Video} x={0} y={0} size={12} />
      </g>
      <g className="text-ink">
        <Glyph icon={UserPlus} x={W - 42} y={Room.Top + 11} size={12} />
        <Glyph icon={Settings} x={W - 20} y={Room.Top + 11} size={12} />
      </g>
      <line x1="-3" y1={line + 0.5} x2={W + 3} y2={line + 0.5} className="stroke-hair" />

      <Message y={34} name="Eva" at="21:08">
        {t("tour.scene.asked")}
      </Message>
      {/* The answer, naming Tomas. */}
      <g opacity={sent} transform={`translate(0 ${mix(8, 0, sent)})`}>
        <Message y={78} name="Matus" at="21:09">
          <tspan className="fill-accent">@Tomas</tspan> {draft}
        </Message>
      </g>

      <ChatComposer frame={f} room={band} y={Room.Top + Room.Height - 40} />
      {call > 0.001 && <Call opacity={call} />}
    </>
  );
}

/** One message: the writer's picture, their name, the time and what they wrote. */
function Message({ y, name, at, children }: { y: number; name: string; at: string; children: React.ReactNode }) {
  return (
    <g>
      <Face cx={18} cy={y + 10} r={9} initial={name.slice(0, 1)} tone={name === "Eva" ? "warn" : name === "Matus" ? "accent" : "ink"} />
      <text x="34" y={y + 8} fontSize="9.5" fontWeight="600" className="fill-ink">
        {name}
        <tspan dx="6" fontSize="8" fontWeight="400" className="fill-muted">
          {at}
        </tspan>
      </text>
      <text x="34" y={y + 22} fontSize="10" className="fill-ink">
        {children}
      </text>
    </g>
  );
}

/** The call, over the conversation: Eva and Matus, side by side. */
function Call({ opacity }: { opacity: number }) {
  const t = useT();
  return (
    <g opacity={opacity} transform={`translate(${W - 214} ${mix(118, 108, opacity)})`}>
      <rect width="206" height="122" rx="8" className="fill-ink" opacity="0.94" />
      {["E", "M"].map((initial, i) => (
        <g key={initial}>
          <rect x={7 + i * 98} y="7" width="94" height="84" rx="5" className={i === 0 ? "fill-warn" : "fill-accent"} opacity="0.85" />
          <text x={54 + i * 98} y="56" fontSize="22" fontWeight="600" textAnchor="middle" className="fill-surface">
            {initial}
          </text>
        </g>
      ))}
      <g className="text-surface">
        <Glyph icon={Video} x={9} y={100} size={11} />
      </g>
      <text x="26" y="109" fontSize="9" className="fill-surface">
        {t("tour.scene.videoCall")}
      </text>
    </g>
  );
}
