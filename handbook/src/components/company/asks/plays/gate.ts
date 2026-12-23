import {mix, noise} from '../../../lander/math';
import {fade, parts, put, type Draw} from '../../acting';

/** Calls from the internet fly at the office's network and bounce off. */
export function play(root: HTMLElement): Draw {
  const calls = parts(root, 'call');
  return (at) =>
    calls.forEach((call, index) => {
      const angle = -2.9 + index * 0.44 + (index > 3 ? 0.5 : 0);
      const flight = (at * 4 + 0.4 + noise(index, 2)) % 1;
      const back = flight > 0.55;
      const part = back ? (flight - 0.55) / 0.45 : flight / 0.55;
      const far = back ? mix(212, 300, part) : mix(330, 212, part);
      const turn = (angle * 180) / Math.PI;
      put(call, 320 + Math.cos(angle) * far, 290 + Math.sin(angle) * far, `rotate(${turn})`);
      fade(call, back ? 1 - part : Math.min(1, part * 3));
    });
}
