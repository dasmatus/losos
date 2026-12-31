/* The commands of the app's screens (src/native/glue.ts and desk.ts),
 * answered in a web page. In the app src-tauri/src/lib.rs answers them.
 *
 * A page cannot look for boxes on the network, nor read a certificate: the
 * web view opens a box only when it trusts the box's certificate itself. */

import { t } from "@/lib/i18n";
import type { View } from "@/native/desk";
import type { Host, Probe, Problem } from "@/native/glue";
import { Address } from "./address";
import type { Bridge } from "./bridge";
import { Start, type Launch } from "./launch";
import { Saved } from "./saved";

enum Wait {
  /** Milliseconds a box has to answer. */
  Box = 10_000,
}

type Args = Record<string, unknown>;

export class Commands {
  readonly #bridge: Bridge;
  readonly #launch: Launch;

  constructor(bridge: Bridge, launch: Launch) {
    this.#bridge = bridge;
    this.#launch = launch;
  }

  install(): void {
    const invoke = (command: string, args: Args = {}) => this.#answer(command, args);
    Object.assign(globalThis, { __TAURI__: { core: { invoke } } });
  }

  async #answer(command: string, args: Args): Promise<unknown> {
    switch (command) {
      case "hosts":
        return Saved.load().map((url): Host => ({ url, kind: "box", signedIn: false, pinned: null }));
      case "discover":
      case "edges":
        return [];
      case "desk":
        return this.#view();
      case "losos_state":
        return { published: false, found: false };
      case "probe":
        return this.#probe(String(args.url));
      case "open_box":
        return this.#open(String(args.url));
      case "set_title":
      case "set_glass":
        return null;
      default:
        throw { code: "losos::telegram", message: `Telegram has no ${command}` } satisfies Problem;
    }
  }

  /** The box opened last opens by itself, except in a frame: from there it
   *  opens in a new tab, which a browser allows only after a press. */
  #view(): View {
    const asks = this.#launch.switching || this.#bridge.framed;
    const straight = asks ? null : (Saved.load()[0] ?? null);
    return { url: null, name: null, running: false, steps: [], tools: [], problem: null, straight, typed: true };
  }

  static #read(url: string): Address {
    const address = Address.read(url);
    if (address === null) throw { code: "losos::bad_url", message: t("telegram.address") } satisfies Problem;
    return address;
  }

  /** Whether the box answers at all: another site's page may not read more. */
  async #probe(url: string): Promise<Probe> {
    const address = Commands.#read(url);
    try {
      await fetch(address.url, { mode: "no-cors", credentials: "omit", cache: "no-store", signal: AbortSignal.timeout(Wait.Box) });
    } catch {
      const message = t(address.near ? "telegram.silent.near" : "telegram.silent.far");
      throw { code: "losos::unreachable", message } satisfies Problem;
    }
    return { url: address.url, certificate: null, pinned: null, changed: false };
  }

  #open(url: string): void {
    const address = Commands.#read(url);
    Saved.remember(address.url);
    if (!this.#bridge.framed) {
      location.replace(address.page);
      return;
    }
    this.#bridge.post("web_app_open_link", { url: address.page });
    // This page stays behind, ready for another box.
    location.hash = Start.Switch;
    location.reload();
  }
}
