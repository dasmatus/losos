import {span} from '../../../lander/math';
import {fade, part, parts, put, type Draw} from '../../acting';

/** Every file's trip begins and ends inside the building. */
export function play(root: HTMLElement): Draw {
  const trip = part<SVGPathElement>(root, 'trip');
  const sheets = parts(root, 'sheet');
  const abroad = part(root, 'abroad');
  const long = trip.getTotalLength();
  return (at) => {
    sheets.forEach((sheet, index) => {
      const lap = (at * 5 + index / 3) % 1;
      const spot = trip.getPointAtLength(long * (lap < 0.5 ? lap * 2 : 2 - lap * 2));
      put(sheet, spot.x, spot.y + 14, 'scale(.8)');
    });
    fade(abroad, span(at, 0.42, 0.6));
  };
}
