import {mix, noise, smooth, span} from '../../../lander/math';
import {fade, part, parts, put, type Draw} from '../../acting';

/** How many of the 11 cells of each row a readable file fills. */
const rows = [9, 7, 10, 4, 0, 9, 8, 5];
export const cells = Array.from({length: 88}, (_, index) => ({column: index % 11, row: Math.floor(index / 11)}));

/** The disk slides out of the box, and what it holds turns to noise. */
export function play(root: HTMLElement): Draw {
  const disk = part(root, 'disk');
  const key = part(root, 'key');
  const dots = parts<SVGRectElement>(root, 'cell');
  return (at) => {
    const out = smooth(span(at, 0.3, 0.75));
    put(disk, mix(330, 440, out), mix(372, 545, out));
    fade(disk, span(at, 0.2, 0.3));
    fade(key, span(out, 0.7, 0.9));
    dots.forEach((dot, index) => {
      const {column, row} = cells[index];
      const start = noise(column, row) * 0.6;
      const lost = span(out, start + 0.1, start + 0.3);
      fade(dot, mix(column < rows[row] ? 0.95 : 0.05, noise(row, column) * 0.85, lost));
      dot.setAttribute('fill', lost > 0.5 && noise(column + 9, row) > 0.6 ? '#48b3c0' : '#eaf5f6');
    });
  };
}
