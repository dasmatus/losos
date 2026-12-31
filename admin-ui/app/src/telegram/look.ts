/* Telegram's bars around the page, in the page's own ground colour. */

import type { Bridge } from "./bridge";

export class Look {
  readonly #bridge: Bridge;
  readonly #within: string;
  #ground = "";

  /** `within` selects what the ground is read from. */
  constructor(bridge: Bridge, within = ":root") {
    this.#bridge = bridge;
    this.#within = within;
  }

  /** The colours now, once the page is drawn, and when the theme changes. */
  follow(): void {
    const paint = () => this.#paint();
    paint();
    requestAnimationFrame(() => requestAnimationFrame(paint));
    window.addEventListener("load", paint);
    matchMedia("(prefers-color-scheme: dark)").addEventListener("change", paint);
    new MutationObserver(paint).observe(document.documentElement, { attributeFilter: ["data-theme"] });
  }

  #paint(): void {
    const drawn = document.querySelector(this.#within);
    if (drawn === null) return;
    // The stylesheets write the ground as #rrggbb, which Telegram takes.
    const ground = getComputedStyle(drawn).getPropertyValue("--ground").trim();
    if (!/^#[0-9a-f]{6}$/i.test(ground) || ground === this.#ground) return;
    this.#ground = ground;
    this.#bridge.post("web_app_set_header_color", { color: ground });
    this.#bridge.post("web_app_set_background_color", { color: ground });
    this.#bridge.post("web_app_set_bottom_bar_color", { color: ground });
  }
}
