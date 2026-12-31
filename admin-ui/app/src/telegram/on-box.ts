/* A box's own page, opened from the LosOS app in Telegram: Telegram's back
 * button goes back in it, its bars take the page's colour, and Settings in
 * its menu leads to another box, as Switch box in the person's menu does.
 * Everywhere else nothing here runs. */

import { Mark } from "./address";
import { Bridge } from "./bridge";
import { Start } from "./launch";
import { Look } from "./look";

enum Kept {
  /** The path the box was opened at, for as long as Telegram shows it. */
  Landing = "losos-telegram-landing",
}

enum Home {
  App = "https://losos.dasmat.us/telegram/",
}

export class OnBox {
  /** Whether this box was opened from the app in Telegram. */
  static get here(): boolean {
    try {
      return sessionStorage.getItem(Kept.Landing) !== null;
    } catch {
      return false;
    }
  }

  static get switchBox(): string {
    return `${Home.App}#${Start.Switch}`;
  }

  /** Called once as the page starts, before the router reads the address. */
  static start(): void {
    const bridge = new Bridge();
    const inside = bridge.present && !bridge.framed;
    const marked = location.hash === Mark.Telegram;
    // LosOS Login leads back without the mark, so the bridge counts as well.
    if (marked || (inside && !OnBox.here)) OnBox.#land();
    if (marked) history.replaceState(history.state, "", location.pathname + location.search);
    if (!OnBox.here || !inside) return;
    new Look(bridge).follow();
    bridge.on("back_button_pressed", () => history.back());
    bridge.on("settings_button_pressed", () => location.assign(OnBox.switchBox));
    bridge.post("web_app_setup_settings_button", { is_visible: true });
    OnBox.#back(bridge);
  }

  static #land(): void {
    try {
      sessionStorage.setItem(Kept.Landing, location.pathname);
    } catch {
      // Without storage the page works, and has no Switch box.
    }
  }

  /** The back button, on every page but the one the box was opened at. */
  static #back(bridge: Bridge): void {
    let shown: boolean | null = null;
    const look = () => {
      const visible = location.pathname !== sessionStorage.getItem(Kept.Landing);
      if (visible === shown) return;
      shown = visible;
      bridge.post("web_app_setup_back_button", { is_visible: visible });
    };
    look();
    window.addEventListener("popstate", look);
    // A page of the router's says nothing when it changes the address.
    new MutationObserver(look).observe(document.body, { childList: true, subtree: true });
  }
}
