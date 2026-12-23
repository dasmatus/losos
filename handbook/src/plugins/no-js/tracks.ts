import {turnAt, rolledAt} from '../../components/lander/dissolve';
import {Arc} from '../../components/lander/arc';
import {mix, noise, smooth, span} from '../../components/lander/math';
import {backAt, climbAt, storyAt} from '../../components/lander/story';
import {Axis, lean, place} from '../../components/lander/way';
import {closeAt, floorAt} from '../../components/company/tower-ride';
import {Track} from './keyframes';
import {Count} from './pictures';

const short = (value: number): string => String(Number(value.toFixed(3)));

/** A property that is a number, over a scene. All of a scene's numbers go
 * into the element's one animation, so the bodies are strung together. */
const line = (property: string, read: (at: number) => number, slack: number): string =>
  new Track((at) => short(read(at)), slack).css(property);

const sea = 3860;

/** Where the salmon breaks the surface: out of the sea, then into the lake. */
function crossings(): {out: number; into: number} {
  const steps = Array.from({length: 4001}, (_, index) => index / 4000);
  const atSea = (at: number): boolean => place(at, Axis.X) < sea;
  const under = (at: number): boolean => place(at, Axis.Y) > (atSea(at) ? 760 : 440);
  const out = steps.find((at) => !under(at))!;
  return {out, into: steps.find((at) => at > out && !atSea(at) && under(at))!};
}

function river(): string {
  const {out, into} = crossings();
  const lines = [
    line('--to-fish-x', (at) => place(storyAt(at), Axis.X), 0.3),
    line('--to-fish-y', (at) => place(storyAt(at), Axis.Y), 0.3),
    line('--to-turn', (at) => lean(storyAt(at)) * 0.8, 0.003),
    line('--to-climb', (at) => climbAt(storyAt(at)), 0.001),
    line('--to-back', (at) => backAt(storyAt(at)), 0.3),
    line('--crossed', (at) => (storyAt(at) < out ? 0 : storyAt(at) < into ? 1 : 2), 0.001),
  ];
  return `@keyframes hb-river{${lines.join('')}}
[data-part='leap']{--rest-turn:${short(lean(0) * 0.8)}}
[data-part='bursts']{--climb-out:${short(climbAt(out))};--climb-in:${short(climbAt(into))}}`;
}

/** One burst of drops, each a square shadow of one point: spray.ts's throw. */
function burst(name: string): string {
  const drops = Array.from({length: 46}, (_, drop) => {
    const turn = -Math.PI * (0.15 + 0.7 * noise(drop, 1));
    const push = 3 + noise(drop, 2) * 9;
    return {x: (noise(drop, 3) - 0.5) * 120, across: Math.cos(turn) * push, up: Math.sin(turn) * push * 1.3};
  });
  const frames = Array.from({length: 17}, (_, step) => {
    const age = step * 5;
    const shadows = drops.map(({x, across, up}) => {
      const down = up * age + 0.21 * age * (age + 1);
      const half = down > 24 && up + 0.42 * age > 0 ? 0 : 7 * (1 - age / 80);
      return `${Math.round(x + across * age + half)}px ${Math.round(down + half)}px 0 ${short(half)}px`;
    });
    return `${short(step * 6.25)}%{box-shadow:${shadows.join(',')}}`;
  });
  return `@keyframes ${name}{${frames.join('')}}`;
}

/** Which of the pictures (pictures.ts) each cell layer shows. */
function layers(): string {
  const floods = Array.from({length: Count.FloodLevels}, (_, level) => [
    `[data-part='flooding']>:nth-child(${level + 1}){background-image:url(flood-${level}.png)}`,
  ]);
  const turns = Array.from({length: Count.Turns}, (_, index) => [
    `[data-part='film']>:nth-child(${index * 2 + 2}){background-image:url(teal-${index}.png)}`,
    `[data-part='film']>:nth-child(${index * 2 + 3}){mask-image:url(turn-${index}.png)}`,
  ]);
  return [...floods, ...turns].flat().join('');
}

/** The drum of words, and how wide the chip opens for each of them. */
function words(): string {
  const count = Count.Turns + 1;
  const rolled = (at: number): number => rolledAt(turnAt(at, count));
  const widths = Array.from({length: count}, (_, word) => {
    const open = (at: number): string => `${short(span(Math.abs(rolled(at) - word), 0.75, 0.25))}fr`;
    const name = `hb-word-${word}`;
    return `@keyframes ${name}{${new Track(open, 0.01).css('grid-template-columns')}}
[data-part='widths']>:nth-child(${word + 1}){animation-name:${name}}`;
  });
  return `@keyframes hb-rolled{${line('--to-rolled', rolled, 0.004)}}${widths.join('')}`;
}

/** The salmon's picture on its way home, on top of the straight line and
 * the even shrinking pages.css gives it: homing.ts's flight, from `tall`
 * hundredths of the window below the logo, since CSS cannot tell the real one. */
function homing(name: string, tall: number): string {
  const [arc, tilt, logo] = [new Arc({x: 0, y: 0}, {x: 850, y: tall * 8}), -0.35, 0.08];
  const frames = Array.from({length: 35}, (_, step) => {
    const part = step / 34;
    const round = smooth(span(part, 0.72, 1));
    const lift = tall * 1.3 * part * (part - 1);
    const turn = mix(arc.at(1 - part).turn, tilt, round);
    const size = logo ** smooth(part) / mix(1, (logo * 521) / 640, part);
    const side = -Math.cos(Math.PI * round);
    return `${short(part * 100)}%{transform:translateY(${short(lift)}svh) rotate(${short(turn)}rad) scale(${short(size * side)},${short(size)})}`;
  });
  return `@keyframes ${name}{${frames.join('')}}`;
}

/** What every page needs for a salmon that comes home to it. */
export const everywhere = (): string[] => [homing('hb-homing', 62), homing('hb-homing-low', 12)];

/** What the scenes with a stylesheet of their own read from the scroll. */
export const home = (): string[] => [
  river(),
  layers(),
  burst('hb-burst'),
  burst('hb-burst-back'),
  words(),
];

export const company = (): string[] => [
  `@keyframes hb-ride{${line('--to-floor', floorAt, 0.002)}${line('--to-close', closeAt, 0.002)}}`,
];
