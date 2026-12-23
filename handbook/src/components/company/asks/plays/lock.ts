import {span} from '../../../lander/math';
import {fade, parts, type Draw} from '../../acting';

/** The inputs of the lock file, ticked off one by one. */
export function play(root: HTMLElement): Draw {
  const ticks = parts<SVGPathElement>(root, 'tick');
  return (at) =>
    ticks.forEach((tick, index) => {
      const drawn = span(at, 0.12 + index * 0.11, 0.21 + index * 0.11);
      tick.style.strokeDashoffset = String(1 - drawn);
      fade(tick, drawn > 0 ? 1 : 0);
    });
}
