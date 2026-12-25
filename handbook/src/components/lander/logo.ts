import {isHalloween} from '@site/src/lib/logo';
import type {Point} from './arc';

/** The salmon in the logo, which is gone from the sidebar while it swims
 * (leap.module.css hides it by the attribute kept here). */
export class Logo {
  readonly #root = document.documentElement;
  /** How far the logo's salmon points up, in radians. */
  readonly #tilt = -0.35;
  get tilt() { return this.#tilt; }

  /** Whether it may leave at all: not with motion reduced, and not on 31
   * October, when the logo is a plate. */
  get lively(): boolean {
    return !matchMedia('(prefers-reduced-motion: reduce)').matches && !isHalloween();
  }

  get out(): boolean {
    return this.#root.hasAttribute('data-salmon-out');
  }

  set out(gone: boolean) {
    this.#root.toggleAttribute('data-salmon-out', gone);
  }

  /** The picture in the sidebar. The page's frame is made anew with each
   * page, so nobody may hold on to it. */
  inSidebar(): HTMLElement | undefined {
    return this.shown("[data-slot='sidebar-header'] img");
  }

  /** The one over the title, on a phone, where there is no sidebar. */
  overTitle(): HTMLElement | undefined {
    return this.shown("[data-part='mark']");
  }

  shown(selector: string): HTMLElement | undefined {
    const found = document.querySelectorAll<HTMLElement>(selector);
    return [...found].find((mark) => mark.getClientRects().length > 0);
  }
}

export function middle(el: Element): Point {
  const box = el.getBoundingClientRect();
  return {x: box.x + box.width / 2, y: box.y + box.height / 2};
}

/** How small the salmon's canvas must be drawn to match the logo: the photo
 * fills 521 of the canvas's 640 pixels, and all of the logo. */
export function logoSize(mark: HTMLElement, canvas: HTMLElement): number {
  return (mark.offsetWidth * 640) / 521 / canvas.offsetWidth;
}
