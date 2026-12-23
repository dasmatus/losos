import {mix, smooth, span} from '../../../lander/math';
import {fade, part, parts, put, type Draw} from '../../acting';

/** A block's place in the bucket. */
export const shelf = (index: number): [number, number] => [462 + (index % 3) * 44, 372 - Math.floor(index / 3) * 44];

/** The box fills the bucket and dies, and a new one is filled from it.
 * Reduced motion shows the moment between: a new box, a full bucket. */
export function play(root: HTMLElement): Draw {
  const [old, cross, fresh] = ['old', 'cross', 'new'].map((name) => part(root, name));
  const copies = parts(root, 'block');
  return (at) => {
    const dead = span(at, 0.42, 0.5);
    fade(old, 1 - dead * 0.7);
    fade(cross, dead);
    fade(fresh, smooth(span(at, 0.52, 0.6)));
    copies.forEach((copy, index) => {
      const go = smooth(span(at, 0.06 + index * 0.022, 0.2 + index * 0.022));
      const back = smooth(span(at, 0.63 + index * 0.02, 0.77 + index * 0.02));
      const [x, y] = shelf(index);
      const lift = Math.sin(go * Math.PI) * 90 * (1 - back) + Math.sin(back * Math.PI) * 40;
      put(copy, mix(mix(190, x, go), 250, back), mix(mix(185, y, go), 465, back) - lift);
      fade(copy, Math.min(1, go * 6, 1 - span(back, 0.85, 1)));
    });
  };
}
