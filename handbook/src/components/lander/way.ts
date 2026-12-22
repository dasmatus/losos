/** One stop on the salmon's way: scroll progress, then its place in the world. */
type Stop = [at: number, x: number, y: number];

const way: Stop[] = [
  [0, 760, 1010],
  [0.12, 1150, 1040],
  [0.3, 2050, 960],
  [0.46, 2950, 880],
  [0.57, 3560, 930],
  [0.615, 3790, 560],
  [0.65, 3990, 330],
  [0.69, 4190, 520],
  [0.76, 4500, 610],
  [0.9, 5080, 610],
  [1, 5330, 600],
];

export enum Axis {
  X = 1,
  Y = 2,
}

/** Where the salmon is at `at`: a smooth curve through the stops, so the leap is one arc. */
export function place(at: number, axis: Axis): number {
  const index = Math.max(1, way.findIndex((stop) => stop[0] >= at));
  const from = way[index - 1];
  const to = way[index];
  const before = way[Math.max(0, index - 2)];
  const after = way[Math.min(way.length - 1, index + 1)];
  const length = to[0] - from[0];
  const part = (at - from[0]) / length;
  const speedIn = ((to[axis] - before[axis]) / (to[0] - before[0])) * length;
  const speedOut = ((after[axis] - from[axis]) / (after[0] - from[0])) * length;
  const square = part * part;
  const cube = square * part;
  return (
    (2 * cube - 3 * square + 1) * from[axis] +
    (cube - 2 * square + part) * speedIn +
    (3 * square - 2 * cube) * to[axis] +
    (cube - square) * speedOut
  );
}

/** Which way the salmon points at `at`, in radians. */
export function lean(at: number): number {
  const [from, to] = [Math.max(0, at - 0.004), Math.min(1, at + 0.004)];
  return Math.atan2(place(to, Axis.Y) - place(from, Axis.Y), place(to, Axis.X) - place(from, Axis.X));
}
