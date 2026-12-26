import { CaptureLock } from "./capture-lock";

/* Presentation mode: while the screen may be seen by others, everything
 * marked `data-private` (styles/presenting.css) is painted as a striped bar.
 *
 * It turns on from three sources, kept apart so that turning one off does
 * not undo another:
 *   manual   the person's own switch, or Alt+Shift+H (Option+Shift+H);
 *            kept in localStorage so every tab and the next load follow it.
 *   capture  a LosOS page of this box is sharing the screen (a call's
 *            screen share): `holdCapture` beats on a BroadcastChannel, and
 *            every page of the box hears it. A page just opened has heard
 *            nothing yet, so it asks lib/capture-lock.ts first and hides
 *            everything until it is told (`asking`, a few milliseconds).
 *   system   a native shell said the system records or mirrors the
 *            screen, by a `losos:os-capture` event (none sends it yet).
 *
 * A web page cannot tell that another program records it, so on a plain
 * browser only the first two exist. src/theme-boot.ts starts the watch
 * before the first paint, so a reload while presenting never flashes a
 * secret. This file stays free of React for that reason. */

export type PresentingSource = "manual" | "capture" | "system" | "asking";

enum Name {
  Stored = "losos-presenting",
  Channel = "losos-capture",
  Changed = "losos:presenting",
  System = "losos:os-capture",
}

enum Beat {
  /** How often a page that captures says so. */
  Every = 1500,
  /** How long a page goes on trusting the last beat it heard. */
  Trusted = 4500,
}

/* /theme-boot.js and each page's bundle carry their own copy of this
 * file, so the state lives on the window, where both copies find it. */
interface Shared {
  system: boolean;
  heardCapture: number;
  watching: boolean;
  /** Not known yet whether another page shares the screen. */
  asking: boolean;
  /** The switch, while storage does not hold it; null once it does. */
  unkept: boolean | null;
}

class Presenting {
  static get shared(): Shared {
    const host = globalThis as { __LOSOS_PRESENTING__?: Shared };
    host.__LOSOS_PRESENTING__ ??= { system: false, heardCapture: 0, watching: false, asking: false, unkept: null };
    return host.__LOSOS_PRESENTING__;
  }

  static manual(): boolean {
    return Presenting.shared.unkept ?? Presenting.stored() === true;
  }

  /** What storage says of the switch; null when it cannot be read. */
  static stored(): boolean | null {
    try {
      const store = globalThis.localStorage;
      return store ? store.getItem(Name.Stored) === "on" : null;
    } catch {
      return null;
    }
  }

  static onStorage(event: StorageEvent): void {
    if (event.key !== Name.Stored) return;
    Presenting.shared.unkept = null;
    Presenting.apply();
  }

  /** Hide everything until it is known that no other page shares the screen. */
  static async ask(): Promise<void> {
    if (!CaptureLock.possible) return;
    Presenting.shared.asking = true;
    Presenting.apply();
    if (await CaptureLock.held()) Presenting.shared.heardCapture = Date.now();
    Presenting.shared.asking = false;
    Presenting.apply();
  }

  static sources(): PresentingSource[] {
    const out: PresentingSource[] = [];
    if (Presenting.manual()) out.push("manual");
    if (Date.now() - Presenting.shared.heardCapture < Beat.Trusted) out.push("capture");
    if (Presenting.shared.system) out.push("system");
    if (Presenting.shared.asking) out.push("asking");
    return out;
  }

  /** Stamp <html data-presenting="manual capture …"> and tell listeners. */
  static apply(): void {
    if (typeof document === "undefined") return;
    const root = document.documentElement;
    const next = Presenting.sources().join(" ");
    if ((root.dataset["presenting"] ?? "") === next) return;
    if (next === "") delete root.dataset["presenting"];
    else root.dataset["presenting"] = next;
    globalThis.dispatchEvent?.(new Event(Name.Changed));
  }

  static onKey(event: KeyboardEvent): void {
    if (!isPresentingShortcut(event)) return;
    event.preventDefault();
    setManualPresenting(!Presenting.manual());
  }

  static onSystem(event: Event): void {
    Presenting.shared.system = (event as CustomEvent<unknown>).detail === true;
    Presenting.apply();
  }

  static openChannel(): BroadcastChannel | null {
    if (typeof BroadcastChannel === "undefined") return null;
    return new BroadcastChannel(Name.Channel);
  }
}

export function isPresenting(): boolean {
  return Presenting.sources().length > 0;
}

export function presentingSources(): PresentingSource[] {
  return Presenting.sources();
}

/** The event `window` fires whenever the sources change. */
export function presentingEvent(): string {
  return Name.Changed;
}

export function setManualPresenting(on: boolean): void {
  try {
    if (on) globalThis.localStorage?.setItem(Name.Stored, "on");
    else globalThis.localStorage?.removeItem(Name.Stored);
  } catch {
    // Storage refused: the switch lasts as long as this page.
  }
  Presenting.shared.unkept = Presenting.stored() === on ? null : on;
  Presenting.apply();
}

/** Alt+Shift+H, matched on the physical key like Sign out's Alt+Shift+Q,
 *  because Option+Shift+H types "Ó" on a Mac. */
export function isPresentingShortcut(event: KeyboardEvent): boolean {
  return event.altKey && event.shiftKey && !event.ctrlKey && !event.metaKey && event.code === "KeyH";
}

export function presentingKeys(mac: boolean): readonly string[] {
  return mac ? ["⌥", "⇧", "H"] : ["Alt", "Shift", "H"];
}

/** Start following every source. Safe to call more than once. */
export function watchPresenting(): void {
  if (Presenting.shared.watching || typeof window === "undefined") return;
  Presenting.shared.watching = true;
  window.addEventListener("keydown", Presenting.onKey, true);
  window.addEventListener("storage", Presenting.onStorage);
  window.addEventListener(Name.System, Presenting.onSystem);
  Presenting.openChannel()?.addEventListener("message", () => {
    Presenting.shared.heardCapture = Date.now();
    Presenting.apply();
  });
  // A beat that stops (the sharing tab closed) ages out here.
  window.setInterval(Presenting.apply, Beat.Every);
  Presenting.apply();
  // After the channel is open: a share that starts from here on is heard.
  void Presenting.ask();
}

/** Say "this box's screen is being shared" for as long as `track` lives.
 *  Returns the call that stops saying it; the track's end stops it too. */
export function holdCapture(track: MediaStreamTrack): () => void {
  const channel = Presenting.openChannel();
  const beat = () => {
    Presenting.shared.heardCapture = Date.now();
    channel?.postMessage("capture");
    Presenting.apply();
  };
  beat();
  const unlock = CaptureLock.hold(beat);
  const timer = window.setInterval(beat, Beat.Every);
  const release = () => {
    window.clearInterval(timer);
    channel?.close();
    unlock();
    track.removeEventListener("ended", release);
    Presenting.shared.heardCapture = 0;
    Presenting.apply();
  };
  track.addEventListener("ended", release);
  return release;
}
