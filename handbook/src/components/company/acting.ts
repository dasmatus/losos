/* How a scene moves the parts of its drawing. Free of React, so that the
 * build can act every scene out for browsers without scripts too
 * (src/plugins/no-js/). */

export type Draw = (at: number) => void;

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
