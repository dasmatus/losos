/* What Telegram says when it opens the Mini App, in the address's fragment.
 * The fragment also names the person and carries Telegram's signature. LosOS
 * has no use for either, so nothing here reads them and the address loses
 * them before anything else happens. */

enum Kept {
  Platform = "losos-telegram-platform",
}

export enum Start {
  /** Ask which box, instead of opening the last one. */
  Switch = "switch",
}

export class Launch {
  readonly #platform: string | null;
  readonly #switching: boolean;

  private constructor(platform: string | null, switching: boolean) {
    this.#platform = platform;
    this.#switching = switching;
  }

  /** `android`, `ios`, `tdesktop`…; null outside Telegram. */
  get platform(): string | null {
    return this.#platform;
  }

  get switching(): boolean {
    return this.#switching;
  }

  static read(): Launch {
    const fragment = location.hash.slice(1);
    const said = new URLSearchParams(fragment);
    // Back from a box, or loaded again, the fragment is gone.
    const platform = said.get("tgWebAppPlatform") ?? sessionStorage.getItem(Kept.Platform);
    if (platform !== null) sessionStorage.setItem(Kept.Platform, platform);
    const asked = said.get("tgWebAppStartParam") ?? new URLSearchParams(location.search).get("tgWebAppStartParam");
    history.replaceState(null, "", location.pathname);
    return new Launch(platform, fragment === Start.Switch || asked === Start.Switch);
  }
}
