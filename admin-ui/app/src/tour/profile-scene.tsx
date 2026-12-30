/* The Your account step: a banner and a picture are chosen, over the name
 * they belong to. Same rules as the other scenes (overview-scene.tsx). */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { paneById } from "@/screens/settings/panes";
import { useSvgId } from "./glyph";
import { BEAT, E, hitPulse, mix, prog } from "./motion";
import { Person } from "./overview-scene";
import { Face, Heading, Panel, Pill, Section, W, type SceneProps } from "./parts";

export function ProfileScene({ frame: f }: SceneProps) {
  const t = useT();
  const name = React.useContext(Person);
  const clip = useSvgId("tour-banner");

  // Beat 1 the banner button is pressed and the banner comes up; beat 3 the
  // picture's; the end of the loop hands both back.
  const end = 7 * BEAT;
  const bannerPress = hitPulse(f - BEAT, 2, 5);
  const banner = prog(f, BEAT + 6, 2 * BEAT + 10, E.out) * (1 - prog(f, end, end + 24, E.smooth));
  const facePress = hitPulse(f - 3 * BEAT, 2, 5);
  const face = prog(f, 3 * BEAT + 6, 4 * BEAT, E.out) * (1 - prog(f, end, end + 24, E.smooth));
  const scale = mix(0.6, 1, face);

  const strip = { y: 42, h: 92 };
  const edge = strip.y + strip.h;

  return (
    <>
      <defs>
        <clipPath id={clip}>
          <path d={`M 1 ${edge} V ${strip.y + 9} Q 1 ${strip.y + 1} 9 ${strip.y + 1} H ${W - 9} Q ${W - 1} ${strip.y + 1} ${W - 1} ${strip.y + 9} V ${edge} Z`} />
        </clipPath>
      </defs>
      <Heading folds>{t(paneById("account").labelKey)}</Heading>
      <Section y={36}>{t("profile.title")}</Section>
      <Panel y={strip.y} h={150} />

      {/* The banner: the person's plain colour, then a picture of hills on the water. */}
      <g clipPath={`url(#${clip})`}>
        <rect x="0" y={strip.y} width={W} height={strip.h} className="fill-accent-wash" />
        <g opacity={banner}>
          <path d={`M 0 ${strip.y + 62} Q 90 ${strip.y + 22} 180 ${strip.y + 54} T 340 ${strip.y + 40} T ${W} ${strip.y + 50} V ${edge} H 0 Z`} className="fill-accent" opacity="0.55" />
          <path d={`M 0 ${strip.y + 78} Q 120 ${strip.y + 56} 240 ${strip.y + 74} T ${W} ${strip.y + 68} V ${edge} H 0 Z`} className="fill-accent" />
          <circle cx={W - 170} cy={strip.y + 26} r="10" className="fill-warn" opacity="0.8" />
        </g>
      </g>

      {/* The picture, over the banner's edge. */}
      <circle cx="42" cy={edge} r="27" className="fill-surface" />
      <circle cx="42" cy={edge} r="24" className="fill-sunk stroke-line" />
      <g transform={`translate(42 ${edge}) scale(${scale}) translate(-42 ${-edge})`} opacity={face}>
        <Face cx={42} cy={edge} r={24} initial={name.slice(0, 1)} tone={name === "Matus" ? "accent" : "warn"} />
      </g>
      <text x="16" y={edge + 39} fontSize="12" fontWeight="600" className="fill-ink">
        {name}
      </text>
      <text x="16" y={edge + 51} fontSize="9" className="fill-muted">
        @{name.toLowerCase()}
      </text>

      <Panel y={200} h={104} />
      <PictureRow y={200} title={t("profile.picture.title")} button={t("profile.choose")} press={facePress} />
      <PictureRow y={234} title={t("profile.banner.title")} button={t("profile.choose")} press={bannerPress} />
      <text x="16" y="289" fontSize="10" className="fill-ink">
        {t("profile.colour.title")}
      </text>
      {["fill-accent", "fill-ok", "fill-warn", "fill-ink", "fill-muted"].map((tone, i) => (
        <circle key={tone} cx={W - 24 - (4 - i) * 18} cy="286" r="6" className={tone} />
      ))}
      <circle cx={W - 24 - 72} cy="286" r="8.2" fill="none" strokeWidth="1.2" className="stroke-accent" />
    </>
  );
}

/** A row of the profile whose button picks a picture. */
function PictureRow({ y, title, button, press }: { y: number; title: string; button: string; press: number }) {
  return (
    <>
      <text x="16" y={y + 21} fontSize="10" className="fill-ink">
        {title}
      </text>
      <Pill cx={W - 57} cy={y + 17.5} w={82} label={button} press={press} primary={false} />
      <line x1="1" y1={y + 34.5} x2={W - 1} y2={y + 34.5} className="stroke-hair" />
    </>
  );
}
