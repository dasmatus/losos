import {pose, todayAt} from '../../components/company/asks/plays/logs';
import type {Cast} from './cast';
import {Track} from './keyframes';

const short = (value: number): string => String(Number(value.toFixed(2)));

/** The days of the log question. Only the day it is follows the scroll;
 * where each log stands is pose() again, in CSS (css/days.css). The build
 * reads the two ends of its fall from pose(), so a change there shows. */
export function days(cast: Cast): string {
  const count = cast.querySelectorAll("[data-part='day']").length;
  const today = new Track((at) => short(todayAt(at)), 0.02);
  const gone = pose(40);
  const own = Array.from({length: count}, (_, day) => `[data-part='day'][data-nth='${day}']{--day:${day}}`);
  return `@keyframes hb-today{${today.css('--today')}}
[data-scene='plain'] svg{--gone-turn:${short(gone.turn)}deg;--gone-size:${short(gone.size)}}
${own.join('')}`;
}
