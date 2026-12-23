import {mix, smooth, span} from '../../../lander/math';
import {fade, parts, put, type Draw} from '../../acting';

/** Where the log of a day stands, newest first, winding down the wall. */
export function place(age: number): [number, number] {
  const [row, column] = [Math.floor(age / 6), age % 6];
  return [64 + (row % 2 ? 5 - column : column) * 102, 52 + row * 82];
}

/** Which day it is, counted from the first log. */
export const todayAt = (at: number): number => mix(12, 42, smooth(span(at, 0.08, 0.85)));

type Pose = {x: number; y: number; turn: number; size: number; opacity: number};

/** A log `age` days old. Any older than a month drops off. */
export function pose(age: number): Pose {
  const gone = span(age, 30, 34);
  const [x, y] = place(Math.floor(age));
  const [nextX, nextY] = place(Math.floor(age) + 1);
  const step = smooth(age % 1);
  return {
    x: mix(x, nextX, step),
    y: mix(y, nextY, step) + gone * 90,
    turn: gone * 50,
    size: 1 - gone * 0.6,
    opacity: age > 0 ? (1 - gone) * mix(1, 0.35, span(age, 0, 30)) : 0,
  };
}

/** The days pass, one log to each. */
export function play(root: HTMLElement): Draw {
  const logs = parts(root, 'day');
  return (at) =>
    logs.forEach((log, index) => {
      const {x, y, turn, size, opacity} = pose(Math.max(0, todayAt(at) - index));
      put(log, x, y, `rotate(${turn}) scale(${size})`);
      fade(log, opacity);
    });
}
