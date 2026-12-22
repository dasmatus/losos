import {useEffect, useRef, type RefObject} from 'react';
import {follow, Track} from '../lander/scroll';

export type Draw = (at: number) => void;

/** Shows the captions whose stretch `at` is in. The rest are hidden for
 * real, so Tab never lands in one. */
function showCaptions(captions: HTMLElement[], at: number): void {
  for (const caption of captions) {
    const [from, to] = [Number(caption.dataset.from), Number(caption.dataset.to)];
    caption.toggleAttribute('data-on', at > from && at < to + 0.04);
  }
}

/** A section the page's scrolling drives: `--p` and its captions follow the
 * scroll, and `build` returns what else moves. `still` is the moment drawn
 * under reduced motion. `build` must be a function of the module. */
export function useScene(still: number, build: (root: HTMLElement) => Draw): RefObject<HTMLElement | null> {
  const section = useRef<HTMLElement>(null);
  useEffect(() => {
    const root = section.current!;
    const captions = [...root.querySelectorAll<HTMLElement>('[data-caption]')];
    const draw = build(root);
    return follow(root, Track.Pinned, still, (at) => {
      root.style.setProperty('--p', at.toFixed(5));
      showCaptions(captions, at);
      draw(at);
    });
  }, [build, still]);
  return section;
}

export function part<T extends Element = SVGGElement>(root: Element, name: string): T {
  return root.querySelector<T>(`[data-part='${name}']`)!;
}

export function parts<T extends Element = SVGGElement>(root: Element, name: string): T[] {
  return [...root.querySelectorAll<T>(`[data-part='${name}']`)];
}

export function put(el: Element, x: number, y: number, more = ''): void {
  el.setAttribute('transform', `translate(${x.toFixed(2)} ${y.toFixed(2)}) ${more}`);
}

export function fade(el: Element, much: number): void {
  el.setAttribute('opacity', much.toFixed(3));
}
