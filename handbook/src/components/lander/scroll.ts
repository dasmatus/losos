import {clamp, mix} from './math';

export enum Track {
  /** A tall section with a sticky child: 0 to 1 while the child is pinned. */
  Pinned,
  /** An ordinary block: 0 to 1 from its top entering to its bottom leaving. */
  Passing,
}

const reduced = (): MediaQueryList => matchMedia('(prefers-reduced-motion: reduce)');

function progress(el: HTMLElement, track: Track): number {
  const box = el.getBoundingClientRect();
  return track === Track.Pinned
    ? clamp(-box.top / Math.max(1, box.height - innerHeight))
    : clamp((innerHeight - box.top) / (innerHeight + box.height));
}

/** Calls `draw` with the scroll progress of `el`, eased a little behind the
 * wheel. Under reduced motion it draws `still` once and follows nothing.
 * Returns the function that stops it. */
export function follow(el: HTMLElement, track: Track, still: number, draw: (at: number) => void): () => void {
  const motion = reduced();
  let now = -1;
  let last = 0;
  let queued = 0;
  const frame = (time: number): void => {
    queued = 0;
    const want = motion.matches ? still : progress(el, track);
    const step = 1 - Math.exp(-Math.min(64, time - last || 16) / 85);
    last = time;
    const next = now < 0 || motion.matches ? want : mix(now, want, step);
    now = Math.abs(want - next) < 0.0002 ? want : next;
    draw(now);
    if (now !== want) wake();
  };
  const wake = (): void => {
    queued ||= requestAnimationFrame(frame);
  };
  const size = new ResizeObserver(wake);
  size.observe(el);
  addEventListener('scroll', wake, {passive: true});
  addEventListener('resize', wake);
  motion.addEventListener('change', wake);
  wake();
  return () => {
    cancelAnimationFrame(queued);
    size.disconnect();
    removeEventListener('scroll', wake);
    removeEventListener('resize', wake);
    motion.removeEventListener('change', wake);
  };
}

/** Runs `tick` every frame while `el` is on screen, never under reduced
 * motion. Returns the function that stops it. */
export function whileSeen(el: Element, tick: (time: number) => void): () => void {
  const motion = reduced();
  let seen = false;
  let queued = 0;
  const loop = (time: number): void => {
    queued = 0;
    if (!seen || motion.matches) return;
    tick(time);
    start();
  };
  const start = (): void => {
    queued ||= requestAnimationFrame(loop);
  };
  const eye = new IntersectionObserver((entries) => {
    seen = entries.at(-1)?.isIntersecting ?? false;
    if (seen) start();
  });
  eye.observe(el);
  motion.addEventListener('change', start);
  return () => {
    seen = false;
    cancelAnimationFrame(queued);
    eye.disconnect();
    motion.removeEventListener('change', start);
  };
}
