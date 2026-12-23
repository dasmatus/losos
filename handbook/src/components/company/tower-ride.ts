import {mix, smooth, span} from '../lander/math';
import {part, parts, type Draw} from './acting';
import {Plan} from './plan';

/** When the lift moves: one stretch of the scroll for each floor down. */
const moves = [
  [0.1, 0.18],
  [0.28, 0.36],
  [0.46, 0.54],
  [0.64, 0.72],
  [0.8, 0.88],
];

/** Which floor the view is on: 0 above the roof, 5 in the cellar. */
export const floorAt = (at: number): number => moves.reduce((floor, [from, to]) => floor + smooth(span(at, from, to)), 0);

/** How close the view is to the box at the end, 0 to 1. */
export const closeAt = (at: number): number => smooth(span(at, 0.88, 0.97));

/** What each floor sends runs down the cable to the box, which lights up
 * as far as the view has come. */
export function cable(root: HTMLElement): Draw {
  const live = part<SVGPathElement>(root, 'live');
  const pulses = parts<SVGCircleElement>(root, 'pulse');
  const length = live.getTotalLength();
  return (at) => {
    const reach = Math.min(1, 0.02 + (floorAt(at) / 5) * 1.02);
    live.style.strokeDashoffset = String(1 - reach);
    pulses.forEach((pulse, index) => {
      const spot = live.getPointAtLength(length * Math.min(reach, (at * 9 + index / pulses.length) % 1));
      pulse.setAttribute('cx', String(spot.x));
      pulse.setAttribute('cy', String(spot.y));
    });
  };
}

/** The view rides down the building with the page. */
export function ride(root: HTMLElement): Draw {
  const view = part<SVGSVGElement>(root, 'view');
  const live = part<SVGPathElement>(root, 'live');
  const run = cable(root);
  const whole = view.getAttribute('viewBox')!;
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  return (at) => {
    if (reduced.matches) {
      view.setAttribute('viewBox', whole);
      live.style.strokeDashoffset = '0';
      return;
    }
    view.setAttribute('viewBox', frame(view, at, floorAt(at)));
    run(at);
  };
}

/** The part of the drawing on screen: a floor beside its words on a wide
 * page, below them on a narrow one, and closer to the box at the end. */
function frame(view: SVGSVGElement, at: number, floor: number): string {
  const {clientWidth: wide, clientHeight: high} = view;
  const narrow = wide <= 760;
  const close = closeAt(at);
  const fit = narrow
    ? Math.min((wide - 24) / Plan.Wide, (high * 0.96) / Plan.Floor)
    : Math.min((wide * 0.54) / Plan.Wide, (high * 0.84) / Plan.Floor);
  const scale = fit * mix(1, narrow ? 1.2 : 1.3, close);
  const roof = narrow ? 130 : Math.min(200, (high * 0.5 - 165) / fit);
  const middle = mix(roof, Plan.Floor * (floor - 0.5), Math.min(1, floor)) + close * 20;
  const across = narrow ? 0.5 : mix(0.7, 0.8, close);
  const left = mix(Plan.Wide / 2, 325, close) - (wide * across) / scale;
  return [left, middle - high / 2 / scale, wide / scale, high / scale].map((one) => one.toFixed(2)).join(' ');
}
